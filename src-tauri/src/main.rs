// Sin consola negra detrás de la ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod guardado;
mod registro;

use guardado::Guardado;
use nucleo::explicar::{self, CuentaClaude, Explicacion, Lectura, Objetivo};
use nucleo::modelo::{Analisis, Parte};
use nucleo::{inventario, repos};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

/// El proyecto que está en pantalla.
#[derive(Clone)]
struct Abierto {
    analisis: Arc<Analisis>,
    /// Identifica al proyecto entre una vez y otra: `dueño/nombre` o la carpeta.
    clave: String,
}

#[derive(Default)]
struct Estado(Mutex<Option<Abierto>>);

impl Estado {
    fn actual(&self) -> Result<Abierto, String> {
        self.0.lock().map_err(|_| "Error interno")?.clone().ok_or_else(|| "Primero abre un proyecto".into())
    }
}

#[derive(Serialize)]
struct Proyecto {
    analisis: Arc<Analisis>,
    /// `dueño/nombre` si vino de GitHub.
    repo: Option<String>,
    hay_claude: bool,
    permiso_claude: bool,
}

#[derive(Serialize)]
struct Lista {
    repos: Vec<repos::Repo>,
    aviso: Option<String>,
}

/// Los trabajos lentos van en otro hilo para que la ventana no se congele.
async fn aparte<T: Send + 'static>(f: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
}

#[tauri::command]
async fn listar_repos() -> Result<Lista, String> {
    aparte(|| {
        Ok(match repos::listar() {
            Ok(repos) => Lista { repos, aviso: None },
            Err(e) => Lista { repos: repos::descargados(), aviso: Some(e.to_string()) },
        })
    })
    .await
}

fn analizar(raiz: PathBuf, nombre: &str, clave: &str) -> anyhow::Result<Analisis> {
    nucleo::analizar(&raiz, nombre, &Guardado::leer(clave).correcciones)
}

fn mostrar(estado: &Estado, analisis: Analisis, clave: String, repo: Option<String>) -> Result<Proyecto, String> {
    let analisis = Arc::new(analisis);
    let permiso_claude = Guardado::leer(&clave).permiso_claude;
    *estado.0.lock().map_err(|_| "Error interno")? = Some(Abierto { analisis: analisis.clone(), clave });
    Ok(Proyecto { analisis, repo, hay_claude: explicar::programa_claude().is_some(), permiso_claude })
}

#[tauri::command]
async fn abrir_repo(estado: State<'_, Estado>, nombre: String, actualizar: bool) -> Result<Proyecto, String> {
    let (analisis, nombre) = aparte(move || {
        let nombre = repos::leer_nombre(&nombre)?;
        let raiz = repos::traer(&nombre, actualizar)?;
        let corto = nombre.rsplit('/').next().unwrap_or(&nombre).to_owned();
        Ok((analizar(raiz, &corto, &nombre)?, nombre))
    })
    .await?;
    mostrar(&estado, analisis, nombre.clone(), Some(nombre))
}

/// Pide una carpeta con la ventana de Windows. `None` si la persona canceló.
#[tauri::command]
async fn abrir_carpeta(app: AppHandle, estado: State<'_, Estado>) -> Result<Option<Proyecto>, String> {
    let elegida = aparte(move || {
        let Some(c) = app.dialog().file().set_title("Elige la carpeta del proyecto").blocking_pick_folder() else {
            return Ok(None);
        };
        let raiz = c.into_path()?;
        let clave = raiz.to_string_lossy().into_owned();
        let nombre = raiz.file_name().map_or(clave.clone(), |n| n.to_string_lossy().into_owned());
        Ok(Some((analizar(raiz, &nombre, &clave)?, clave)))
    })
    .await?;
    elegida.map(|(analisis, clave)| mostrar(&estado, analisis, clave, None)).transpose()
}

#[tauri::command]
async fn leer_archivo(estado: State<'_, Estado>, id: String) -> Result<String, String> {
    let a = estado.actual()?.analisis;
    aparte(move || {
        // Solo archivos del proyecto abierto.
        let f = a.archivos.iter().find(|f| f.id == id);
        let f = f.ok_or_else(|| anyhow::anyhow!("Ese archivo no es parte del proyecto"))?;
        if f.sensible {
            anyhow::bail!("Este archivo puede tener claves, así que no se muestra.");
        }
        let datos = std::fs::read(inventario::ubicar(a.raiz.as_ref(), &id)?)?;
        if datos.iter().take(4_000).any(|b| *b == 0) {
            anyhow::bail!("Este archivo no es texto: es una imagen, una letra u otro formato.");
        }
        Ok(String::from_utf8_lossy(&datos).into_owned())
    })
    .await
}

/// Una imagen del proyecto abierto, lista para un `<img>`. No sale de la PC.
#[tauri::command]
async fn leer_imagen(estado: State<'_, Estado>, id: String) -> Result<String, String> {
    let a = estado.actual()?.analisis;
    aparte(move || {
        let f = a.archivos.iter().find(|f| f.id == id);
        let f = f.ok_or_else(|| anyhow::anyhow!("Ese archivo no es parte del proyecto"))?;
        nucleo::imagen::leer(a.raiz.as_ref(), f)
    })
    .await
}

/// Cambia un archivo de parte, o vuelve a la automática con `None`.
#[tauri::command]
async fn corregir(estado: State<'_, Estado>, id: String, parte: Option<Parte>) -> Result<Arc<Analisis>, String> {
    let Abierto { analisis: antes, clave } = estado.actual()?;
    let copia = clave.clone();
    let nuevo = aparte(move || {
        let mut g = Guardado::leer(&copia);
        match parte {
            Some(p) => g.correcciones.insert(id, p),
            None => g.correcciones.remove(&id),
        };
        g.escribir(&copia)?;
        nucleo::analizar(antes.raiz.as_ref(), &antes.nombre, &g.correcciones)
    })
    .await?;
    let analisis = Arc::new(nuevo);
    *estado.0.lock().map_err(|_| "Error interno")? = Some(Abierto { analisis: analisis.clone(), clave });
    Ok(analisis)
}

#[tauri::command]
async fn permitir_claude(estado: State<'_, Estado>) -> Result<(), String> {
    let clave = estado.actual()?.clave;
    aparte(move || {
        let mut g = Guardado::leer(&clave);
        g.permiso_claude = true;
        g.escribir(&clave)
    })
    .await
}

#[tauri::command]
async fn explicacion_guardada(estado: State<'_, Estado>, objetivo: Objetivo) -> Result<Option<Explicacion>, String> {
    let a = estado.actual()?.analisis;
    aparte(move || Ok(explicar::guardada(&a, &objetivo))).await
}

#[tauri::command]
async fn explicar_con_claude(estado: State<'_, Estado>, objetivo: Objetivo) -> Result<Explicacion, String> {
    let Abierto { analisis, clave } = estado.actual()?;
    aparte(move || {
        con_permiso(&clave)?;
        explicar::explicar(&analisis, &objetivo)
    })
    .await
}

fn con_permiso(clave: &str) -> anyhow::Result<()> {
    // La interfaz ya pregunta, pero el permiso se comprueba aquí, donde sale la información.
    if !Guardado::leer(clave).permiso_claude {
        anyhow::bail!("Falta tu permiso para enviar partes de este proyecto a Claude.");
    }
    Ok(())
}

#[tauri::command]
async fn lectura_guardada(estado: State<'_, Estado>, id: String) -> Result<Option<Lectura>, String> {
    let a = estado.actual()?.analisis;
    aparte(move || Ok(explicar::lectura_guardada(&a, &id))).await
}

#[tauri::command]
async fn leer_con_claude(estado: State<'_, Estado>, id: String) -> Result<Lectura, String> {
    let Abierto { analisis, clave } = estado.actual()?;
    aparte(move || {
        con_permiso(&clave)?;
        explicar::leer_paso_a_paso(&analisis, &id)
    })
    .await
}

/// Con qué cuenta de Claude se piden las explicaciones: la de quien usa esta PC.
#[tauri::command]
async fn cuenta_claude() -> Result<Option<CuentaClaude>, String> {
    aparte(|| Ok(explicar::cuenta_claude())).await
}

fn main() {
    registro::anotar_fallas();
    registro::anotar(concat!("se abrió la versión ", env!("CARGO_PKG_VERSION")));
    let abierto = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Estado::default())
        .invoke_handler(tauri::generate_handler![
            listar_repos,
            abrir_repo,
            abrir_carpeta,
            leer_archivo,
            leer_imagen,
            corregir,
            permitir_claude,
            explicacion_guardada,
            explicar_con_claude,
            lectura_guardada,
            leer_con_claude,
            cuenta_claude,
        ])
        .on_window_event(registro::evento)
        .run(tauri::generate_context!());
    if let Err(e) = abierto {
        registro::anotar(&format!("no se pudo abrir la ventana: {e}"));
        std::process::exit(1);
    }
}
