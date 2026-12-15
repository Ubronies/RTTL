#![windows_subsystem = "windows"]
mod ttl;

use slint::SharedString;
use std::os::windows::process::CommandExt;

slint::include_modules!();

fn show(v: Option<u32>) -> SharedString {
    v.map_or("—".into(), |n| n.to_string().into())
}

fn refresh(ui: &AppWindow) {
    ui.set_cur_v4(show(ttl::read_ttl(false)));
    ui.set_cur_v6(show(ttl::read_ttl(true)));
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    refresh(&ui);

    let weak = ui.as_weak();
    // shortcut: netsh вызывается в UI-потоке (~0.2 с подвисания), выносить в поток, если станет заметно.
    ui.on_apply(move |input, with_v6| {
        let ui = weak.unwrap();
        let Some(n) = ttl::parse_ttl(&input) else {
            ui.set_status_ok(false);
            ui.set_status("Нужно число от 1 до 255".into());
            return;
        };
        ttl::remove_legacy_registry();
        let mut parts = vec![];
        let mut ok = true;
        for (v6, name) in [(false, "IPv4"), (true, "IPv6")] {
            if v6 && !with_v6 {
                continue;
            }
            // netsh может ответить «успех», не поменяв значение, поэтому сверяемся с системой.
            match ttl::apply_ttl(n, v6).and_then(|()| match ttl::read_ttl(v6) {
                Some(cur) if cur == n as u32 => Ok(()),
                cur => Err(format!("не применилось, сейчас {}", show(cur))),
            }) {
                Ok(()) => parts.push(format!("{name} ✓")),
                Err(e) => {
                    ok = false;
                    parts.push(format!("{name} ✗ {e}"));
                }
            }
        }
        refresh(&ui);
        ui.set_status_ok(ok);
        ui.set_status(format!("TTL {n}: {}", parts.join("   ")).into());
    });

    ui.on_open_url(|url| {
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", url.as_str()])
            .creation_flags(0x0800_0000)
            .spawn();
    });

    ui.run()
}
