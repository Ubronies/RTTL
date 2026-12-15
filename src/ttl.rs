//! Чтение и запись системного TTL (IPv4) и hop limit (IPv6).
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows_sys::Win32::NetworkManagement::IpHelper::{GetIpStatisticsEx, MIB_IPSTATS_LH};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const AF_INET: u32 = 2;
const AF_INET6: u32 = 23;

/// Разбирает ввод пользователя: число 1–255, иначе None.
pub fn parse_ttl(s: &str) -> Option<u8> {
    s.trim().parse::<u8>().ok().filter(|&n| n > 0)
}

/// Текущий TTL из стека Windows (не зависит от языка системы). None, если протокол выключен.
pub fn read_ttl(v6: bool) -> Option<u32> {
    let mut stats: MIB_IPSTATS_LH = unsafe { std::mem::zeroed() };
    let rc = unsafe { GetIpStatisticsEx(&mut stats, if v6 { AF_INET6 } else { AF_INET }) };
    (rc == 0).then_some(stats.dwDefaultTTL)
}

fn run(exe: &str, args: &[&str]) -> Result<(), String> {
    let out = Command::new(exe)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("{exe}: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    // Без консоли netsh пишет в OEM (866) или UTF-8, смотря по настройке Windows; нечитаемое заменяем кодом выхода.
    let msg = String::from_utf8(out.stdout).unwrap_or_default().trim().to_string();
    Err(if msg.is_empty() { format!("{exe}: код {}", out.status) } else { msg })
}

/// Применяет TTL для одного протокола сразу и навсегда.
/// store=persistent пишет только «после ребута», поэтому отдельно ставим и active.
pub fn apply_ttl(ttl: u8, v6: bool) -> Result<(), String> {
    let limit = format!("defaultcurhoplimit={ttl}");
    let proto = if v6 { "ipv6" } else { "ipv4" };
    for store in ["store=active", "store=persistent"] {
        run("netsh", &["int", proto, "set", "glob", &limit, store])?;
    }
    Ok(())
}

/// Удаляет DefaultTTL из реестра, оставленный старой TTLP, чтобы после ребута не спорил с netsh.
pub fn remove_legacy_registry() {
    // Ошибка = значения нет, это нормально.
    let _ = run("reg", &["delete", r"HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters", "/v", "DefaultTTL", "/f"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ttl_bounds() {
        assert_eq!(parse_ttl("65"), Some(65));
        assert_eq!(parse_ttl(" 128 "), Some(128));
        assert_eq!(parse_ttl("255"), Some(255));
        for bad in ["0", "256", "", "abc", "-1", "6 5"] {
            assert_eq!(parse_ttl(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn read_ttl_v4_is_sane() {
        let n = read_ttl(false).expect("IPv4 есть всегда");
        assert!((1..=255).contains(&n));
    }

    /// Значение hop limit в постоянном хранилище netsh (первая строка после "----").
    fn persistent(v6: bool) -> String {
        let out = Command::new("netsh")
            .args(["int", if v6 { "ipv6" } else { "ipv4" }, "show", "global", "store=persistent"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let line = text.lines().skip_while(|l| !l.starts_with("---")).nth(1).unwrap_or_default();
        line.rsplit(':').next().unwrap_or_default().trim().to_string()
    }

    /// Меняет настоящий TTL системы и возвращает исходный. Нужен админ:
    /// `cargo test --release -- --include-ignored` из админской консоли.
    #[test]
    #[ignore]
    fn apply_roundtrip_needs_admin() {
        for v6 in [false, true] {
            let original = read_ttl(v6).expect("протокол включён") as u8;
            let set = apply_ttl(65, v6);
            let (active, stored) = (read_ttl(v6), persistent(v6));
            // Возвращаем исходное до проверок, чтобы упавший тест не оставил систему на 65.
            apply_ttl(original, v6).expect("вернуть исходное");
            set.expect("netsh 65");
            assert_eq!(active, Some(65), "текущее v6={v6}");
            assert_eq!(stored, "65", "постоянное v6={v6}");
            assert_eq!(read_ttl(v6), Some(original as u32));
        }
    }
}
