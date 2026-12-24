use catatan_gta::{dasar::Lokasi, pantau, simpanan};
use std::{env, path::PathBuf, process::ExitCode};

const BANTUAN: &str = "catatan-gta-pencatat pantau         keep running: feed the monitor, record sessions, show results
catatan-gta-pencatat impor          process logs not recorded yet (--ulang: all of them)
catatan-gta-pencatat impor-vodka F  import sessions from a given launcher.log";

fn main() -> ExitCode {
    let lok = Lokasi::baku();
    let arg: Vec<String> = env::args().skip(1).collect();
    let hasil = match arg.first().map(String::as_str) {
        Some("pantau") => pantau::pantau(&lok),
        Some("impor") => lok.siapkan().map(|()| {
            let h = simpanan::impor(&lok, arg.iter().any(|a| a == "--ulang"));
            h.baru.iter().for_each(|s| println!("{}: {:?}", s.id, s.ringkas));
            h.gagal.iter().for_each(|g| eprintln!("failed: {g}"));
        }),
        Some("impor-vodka") => lok.siapkan().map(|()| simpanan::impor_vodka(&lok, &arg[1..].iter().map(PathBuf::from).collect::<Vec<_>>(), true)),
        _ => {
            eprintln!("{BANTUAN}");
            return ExitCode::from(2);
        }
    };
    match hasil {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("catatan-gta: {e}");
            ExitCode::FAILURE
        }
    }
}
