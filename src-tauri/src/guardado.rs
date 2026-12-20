//! Lo que la persona decidió sobre cada proyecto. Vive fuera del proyecto: nunca se escribe en él.

use nucleo::Correcciones;
use nucleo::procesos::carpeta_datos;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Guardado {
    pub proyecto: String,
    pub permiso_claude: bool,
    pub correcciones: Correcciones,
}

fn lugar(clave: &str) -> anyhow::Result<PathBuf> {
    // La clave puede ser una ruta de Windows: se deja solo lo que vale como nombre de archivo.
    let limpio: String = clave.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    let corto: String = limpio.chars().rev().take(60).collect::<Vec<_>>().into_iter().rev().collect();
    // FNV-1a: dos rutas distintas no deben terminar en el mismo archivo.
    let h = clave.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    Ok(carpeta_datos()?.join("proyectos").join(format!("{corto}-{h:016x}.json")))
}

impl Guardado {
    pub fn leer(clave: &str) -> Self {
        lugar(clave)
            .and_then(|l| Ok(std::fs::read_to_string(l)?))
            .and_then(|t| Ok(serde_json::from_str(&t)?))
            .unwrap_or_default()
    }

    pub fn escribir(&mut self, clave: &str) -> anyhow::Result<()> {
        self.proyecto = clave.to_owned();
        let l = lugar(clave)?;
        std::fs::create_dir_all(l.parent().expect("padre"))?;
        Ok(std::fs::write(l, serde_json::to_string_pretty(self)?)?)
    }
}
