//! Lanza otros programas (gh, git, claude) sin ventanas negras y con tiempo límite.

use anyhow::{Context, Result, bail};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Carpeta propia del programa: repos descargados, explicaciones y correcciones.
pub fn carpeta_datos() -> Result<PathBuf> {
    let casa = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    Ok(PathBuf::from(casa.context("No se encontró tu carpeta de usuario")?).join(".mapa-codigo"))
}

/// Busca un programa en el PATH y en los lugares donde suele instalarse.
pub fn buscar(nombre: &str, otros: &[PathBuf]) -> Option<PathBuf> {
    let archivo = format!("{nombre}{}", std::env::consts::EXE_SUFFIX);
    let en_path = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .map(|d| d.join(&archivo));
    en_path.chain(otros.iter().cloned()).find(|p| p.is_file())
}

pub fn preparar(programa: &Path) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(programa);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

pub struct Salida {
    pub bien: bool,
    pub texto: String,
    pub error: String,
}

/// Corre el programa, le pasa `entrada` y lo detiene si se pasa del límite.
pub fn correr(mut c: Command, entrada: &str, limite: Duration) -> Result<Salida> {
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut hijo = c.spawn().with_context(|| format!("No se pudo abrir {}", c.get_program().to_string_lossy()))?;

    let mut hacia = hijo.stdin.take().expect("stdin");
    let entrada = entrada.to_owned();
    // En hilos aparte: si el programa llena su salida mientras escribimos, ninguno de los dos se traba.
    std::thread::spawn(move || {
        let _ = hacia.write_all(entrada.as_bytes());
    });
    let leer = |mut r: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut v = Vec::new();
            let _ = r.read_to_end(&mut v);
            String::from_utf8_lossy(&v).into_owned()
        })
    };
    let texto = leer(Box::new(hijo.stdout.take().expect("stdout")));
    let error = leer(Box::new(hijo.stderr.take().expect("stderr")));

    let inicio = Instant::now();
    let estado = loop {
        if let Some(e) = hijo.try_wait()? {
            break e;
        }
        if inicio.elapsed() > limite {
            let _ = hijo.kill();
            let _ = hijo.wait();
            bail!("Tardó más de {} segundos y se detuvo. Prueba otra vez.", limite.as_secs());
        }
        std::thread::sleep(Duration::from_millis(40));
    };
    Ok(Salida {
        bien: estado.success(),
        texto: texto.join().unwrap_or_default(),
        error: error.join().unwrap_or_default(),
    })
}
