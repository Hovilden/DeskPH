//! Extras opcionales: Papelera de reciclaje (vaciar, contar elementos, ícono según estado).

use crate::icons::run_shell_icon;
use crate::powershell;
use std::time::Duration;

/// Cantidad de elementos en la Papelera. `(hay_elementos, cantidad)`.
pub fn recycle_bin_has_items() -> (bool, u32) {
    let out = powershell::run_command(
        "(New-Object -ComObject Shell.Application).NameSpace(0xA).Items().Count",
        Duration::from_secs(5),
    );
    match out {
        Some(o) if o.success => {
            let n = o.stdout.trim().parse::<u32>().unwrap_or(0);
            (n > 0, n)
        }
        _ => (false, 0),
    }
}

/// Vacía la Papelera sin confirmación (no requiere administrador).
pub fn empty_recycle_bin() -> Result<(), String> {
    let out = powershell::run_command(
        "Clear-RecycleBin -Force -ErrorAction SilentlyContinue; exit 0",
        Duration::from_secs(15),
    );
    match out {
        Some(o) if o.success => Ok(()),
        Some(_) => Err("No se pudo vaciar la Papelera (tiempo agotado o error de PowerShell)".into()),
        None => Err("No se pudo ejecutar PowerShell".into()),
    }
}

/// Ícono actual de la Papelera (vacía o llena), 256 px, como data URL PNG.
/// Se consulta el CLSID directamente: Windows resuelve el estado vacía/llena.
pub fn recycle_bin_icon() -> Option<String> {
    run_shell_icon("path", "::{645FF040-5081-101B-9F08-00AA002F954E}", 0, "", Duration::from_secs(15))
}
