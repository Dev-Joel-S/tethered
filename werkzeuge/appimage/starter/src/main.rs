//! Der Anfang des AppImage. Hinter diesem Programm hängt ein SquashFS mit dem Spiel.
//!
//! Beim ersten Start packt es das Spiel nach ~/.cache/tethered-appimage aus, danach startet es sofort.
//! Es ist statisch gebaut und braucht kein FUSE, deshalb läuft es auch auf NixOS.

use std::error::Error;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, exit};
use std::{env, io};

use backhand::{FilesystemReader, InnerNode};

type Ergebnis<T> = Result<T, Box<dyn Error>>;

fn main() {
    if let Err(fehler) = starten() {
        eprintln!("Tethered lässt sich nicht starten: {fehler}");
        exit(1);
    }
}

fn starten() -> Ergebnis<()> {
    let ich = fs::read_link("/proc/self/exe")?;
    let beginn = ende_des_programms(&ich)?;
    let mut argumente = env::args_os().skip(1).peekable();
    match argumente.peek().and_then(|a| a.to_str()) {
        Some("--appimage-offset") => {
            println!("{beginn}");
            return Ok(());
        }
        Some("--appimage-extract") => {
            auspacken(&ich, beginn, Path::new("squashfs-root"))?;
            println!("squashfs-root");
            return Ok(());
        }
        _ => {}
    }
    let ordner = bereitlegen(&ich, beginn)?;
    let fehler = Command::new(ordner.join("AppRun"))
        .args(argumente)
        .env("APPIMAGE", &ich)
        .env("APPDIR", &ordner)
        .env("OWD", env::current_dir().unwrap_or_default())
        .exec();
    Err(fehler.into())
}

/// Die Abschnittstabelle ist das Letzte im Programm, direkt dahinter beginnt das SquashFS.
fn ende_des_programms(pfad: &Path) -> io::Result<u64> {
    let mut kopf = [0u8; 64];
    File::open(pfad)?.read_exact(&mut kopf)?;
    let zahl = |von: usize| u64::from(u16::from_le_bytes([kopf[von], kopf[von + 1]]));
    let tabelle = u64::from_le_bytes(kopf[40..48].try_into().unwrap());
    Ok(tabelle + zahl(58) * zahl(60))
}

/// Jede Fassung bekommt einen eigenen Ordner, ältere fliegen raus.
fn bereitlegen(ich: &Path, beginn: u64) -> Ergebnis<PathBuf> {
    let zwischen = env::var_os("XDG_CACHE_HOME").filter(|w| !w.is_empty()).map(PathBuf::from);
    let zwischen = zwischen.or_else(|| env::var_os("HOME").map(|h| Path::new(&h).join(".cache")));
    let alle = zwischen.ok_or("HOME ist nicht gesetzt.")?.join("tethered-appimage");
    let name = kennung(ich, beginn)?;
    let ziel = alle.join(&name);
    if ziel.join("AppRun").exists() {
        return Ok(ziel);
    }
    fs::create_dir_all(&alle)?;
    let neu = alle.join(format!("{name}.{}", std::process::id()));
    auspacken(ich, beginn, &neu)?;
    if fs::rename(&neu, &ziel).is_err() {
        // Ein zweiter Start war schneller.
        fs::remove_dir_all(&neu)?;
    }
    for alt in fs::read_dir(&alle)?.flatten() {
        let alt_name = alt.file_name().to_string_lossy().into_owned();
        if alt_name != name && alt_name.len() == 16 && alt_name.chars().all(|z| z.is_ascii_hexdigit()) {
            let _ = fs::remove_dir_all(alt.path());
        }
    }
    Ok(ziel)
}

/// Größe, Baudatum und Aufbau stehen im Kopf des SquashFS.
fn kennung(ich: &Path, beginn: u64) -> io::Result<String> {
    let mut datei = File::open(ich)?;
    let mut kopf = [0u8; 96];
    datei.seek(SeekFrom::Start(beginn))?;
    datei.read_exact(&mut kopf)?;
    let mut summe = DefaultHasher::new();
    (kopf, datei.metadata()?.len()).hash(&mut summe);
    Ok(format!("{:016x}", summe.finish()))
}

fn auspacken(ich: &Path, beginn: u64, ziel: &Path) -> Ergebnis<()> {
    let archiv = FilesystemReader::from_reader_with_offset(BufReader::new(File::open(ich)?), beginn)?;
    for knoten in archiv.files() {
        let pfad = ziel.join(knoten.fullpath.strip_prefix("/").unwrap_or(&knoten.fullpath));
        match &knoten.inner {
            InnerNode::Dir(_) => fs::create_dir_all(&pfad)?,
            InnerNode::Symlink(l) => symlink(&l.link, &pfad)?,
            InnerNode::File(f) => {
                let mut heraus = File::create(&pfad)?;
                io::copy(&mut archiv.file(f).reader(), &mut heraus)?;
                heraus.set_permissions(fs::Permissions::from_mode(u32::from(knoten.header.permissions)))?;
            }
            _ => {}
        }
    }
    Ok(())
}
