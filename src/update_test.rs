use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;

/// The bytes the stand-in server hands out as installer.
const ISI: &str = "ISI INSTALLER";

/// Lowercase hex SHA-256, the form GitHub reports and the form fetch() compares.
fn sidik(b: &[u8]) -> String {
    sha256(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// A release object as GitHub returns it, with these assets.
fn rilis(tag: &str, aset: &[String]) -> String {
    format!(r#"{{"tag_name":"{tag}","assets":[{}]}}"#, aset.join(","))
}

/// One asset. A None field is left out, the way GitHub omits a digest for an asset without one.
fn aset(name: Option<&str>, url: Option<&str>, digest: Option<&str>) -> String {
    let mut f = Vec::new();
    if let Some(n) = name {
        f.push(format!(r#""name":"{n}""#));
    }
    if let Some(u) = url {
        f.push(format!(r#""browser_download_url":"{u}""#));
    }
    if let Some(d) = digest {
        f.push(format!(r#""digest":"{d}""#));
    }
    format!("{{{}}}", f.join(","))
}

/// A stand-in for GitHub, so no test needs the network: the address of the server and its listener. Ask for
/// /<i> to get page i, and for /setup to get the installer bytes.
fn hantu() -> (String, TcpListener) {
    let srv = TcpListener::bind("127.0.0.1:0").unwrap();
    (format!("http://{}/", srv.local_addr().unwrap()), srv)
}

fn layani(srv: TcpListener, halaman: Vec<String>) {
    std::thread::spawn(move || {
        for c in srv.incoming() {
            let Ok(mut c) = c else { break };
            let mut b = [0u8; 2048];
            let Ok(n) = c.read(&mut b) else { continue };
            let req = String::from_utf8_lossy(&b[..n]).into_owned();
            let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
            let body = match path.as_str() {
                "/setup" => ISI.to_string(),
                p => halaman.get(p.trim_start_matches('/').parse::<usize>().unwrap_or(usize::MAX)).cloned().unwrap_or_default(),
            };
            let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
}

/// A folder of its own per test, so the tests can run side by side.
fn sementara(nama: &str) -> PathBuf {
    std::env::temp_dir().join(format!("ozil-uji-{}-{nama}", std::process::id()))
}

#[test]
fn banding_versi() {
    assert!(newer("v1.0.1", "1.0.0") && newer("1.10", "1.9.9") && newer("2", "1.99.99"));
    assert!(!newer("1.0.0", "1.0.0") && !newer("0.9", "1.0.0") && !newer("beta", "1.0.0") && !newer("1.0.0.1", "1.0.0"));
    // the version that is running is never an update, and neither is an older or unreadable one
    let kini = env!("CARGO_PKG_VERSION");
    assert!(!newer(&format!("v{kini}"), kini) && !newer("v1.0.0", kini) && !newer("v9.1.0-rc1", kini));
}

#[test]
fn nama_installer_per_versi() {
    assert_eq!(setup_name("1.0.1"), "Ozil_v1.0.1.exe");
    assert_eq!(setup_name("1.0.2"), "Ozil_v1.0.2.exe");
    assert_eq!(setup_name("1.1.0"), "Ozil_v1.1.0.exe");
}

#[test]
fn sumber_rilis() {
    let (api, trusted) = source().unwrap();
    assert_eq!(api, "https://api.github.com/repos/StariX37/Ozil/releases/latest");
    assert_eq!(trusted, "https://github.com/StariX37/Ozil/releases/download/");
}

#[test]
fn sidik_hanya_sha256_utuh() {
    let baik = sidik(ISI.as_bytes());
    for d in [format!("sha256:{baik}"), format!("sha256:{}", baik.to_uppercase())] {
        let v: serde_json::Value = serde_json::from_str(&format!(r#"{{"digest":"{d}"}}"#)).unwrap();
        assert_eq!(digest(&v), Some(baik.clone()), "sidik sah harus diterima: {d}");
    }
    for d in [String::new(), "0".repeat(63), "z".repeat(64), format!("sha512:{baik}"), baik.clone()] {
        let v: serde_json::Value = serde_json::from_str(&format!(r#"{{"digest":"{d}"}}"#)).unwrap();
        assert_eq!(digest(&v), None, "sidik tidak layak harus ditolak: {d}");
    }
    let tanpa: serde_json::Value = serde_json::from_str(r#"{"name":"Ozil_v9.1.0.exe"}"#).unwrap();
    assert_eq!(digest(&tanpa), None);
}

/// The installer is downloaded only from the trusted host, only under the name of its own version, and only
/// written when its SHA-256 matches the digest GitHub reported.
#[test]
fn unduh_installer_dan_cocokkan_sidik() {
    let (base, srv) = hantu();
    let benar = sidik(ISI.as_bytes());
    let nama = setup_name("9.1.0");
    let url = format!("{base}setup");
    let halaman = vec![
        rilis("v9.1.0", &[aset(Some(&nama), Some(&url), Some(&format!("sha256:{benar}")))]),
        rilis("v9.1.0", &[aset(Some(&nama), Some(&url), Some(&format!("sha256:{}", "0".repeat(64))))]),
        rilis("v9.1.0", &[aset(Some(&nama), Some("http://lain.test/setup"), Some(&format!("sha256:{benar}")))]),
    ];
    layani(srv, halaman);
    let dir = sementara("unduh");
    let n = check(&format!("{base}0"), &base).expect("rilis baru dengan installer yang cocok harus diterima");
    assert_eq!((n.version.as_str(), n.setup.as_str()), ("9.1.0", "Ozil_v9.1.0.exe"));
    let f = fetch(&n, &dir).unwrap();
    assert_eq!((f.file_name().unwrap().to_str().unwrap(), f.parent().unwrap()), ("Ozil_v9.1.0.exe", dir.as_path()));
    assert_eq!(std::fs::read(&f).unwrap(), ISI.as_bytes());
    std::fs::remove_file(&f).unwrap();
    assert!(fetch(&check(&format!("{base}1"), &base).unwrap(), &dir).is_err(), "sidik yang salah tidak boleh diterima");
    assert!(!f.exists(), "installer dengan sidik salah tidak boleh ditulis");
    assert!(check(&format!("{base}2"), &base).is_none(), "alamat unduhan asing harus ditolak");
    let _ = std::fs::remove_dir(&dir);
}

/// Nothing is offered when the release is incomplete, misnamed, unverifiable, or not newer.
#[test]
fn menolak_rilis_yang_tidak_benar() {
    let (base, srv) = hantu();
    let benar = sidik(ISI.as_bytes());
    let url = format!("{base}setup");
    let pas = |v: &str| aset(Some(&setup_name(v)), Some(&url), Some(&format!("sha256:{benar}")));
    let halaman = vec![
        rilis("v9.1.0", &[]),                                       // no assets
        rilis("v9.1.0", &[aset(Some(&setup_name("9.0.0")), Some(&url), Some(&format!("sha256:{benar}")))]), // other version's name
        rilis("v9.1.0", &[aset(Some("Ozil-Portable.zip"), Some(&url), Some(&format!("sha256:{benar}")))]),  // not the installer
        rilis("v9.1.0", &[aset(Some(&setup_name("9.1.0")), Some(&url), None)]),                                // no digest
        rilis("v9.1.0", &[aset(Some(&setup_name("9.1.0")), Some(&url), Some("sha256:pendek"))]),               // short digest
        rilis("v9.1.0", &[aset(Some(&setup_name("9.1.0")), Some(&url), Some("bukan-sidik"))]),                 // wrong algorithm
        r#"{"tag_name":"v9.1.0"}"#.to_string(),                                            // no assets field
        format!(r#"{{"assets":[{}]}}"#, pas("9.1.0")),                                     // no tag
        rilis("bukan-versi", &[pas("9.1.0")]),                                             // unreadable tag
        rilis("v9.1", &[aset(Some(&setup_name("9.1.0")), Some(&url), Some(&format!("sha256:{benar}")))]),      // asset of another name
        rilis("v1.0.0", &[aset(Some(&setup_name("1.0.0")), Some(&url), Some(&format!("sha256:{benar}")))]),    // older
        rilis(&format!("v{}", env!("CARGO_PKG_VERSION")), &[pas(env!("CARGO_PKG_VERSION"))]),                 // equal
    ];
    let jumlah = halaman.len();
    layani(srv, halaman);
    for i in 0..jumlah {
        assert!(check(&format!("{base}{i}"), &base).is_none(), "halaman {i} tidak boleh ditawarkan sebagai pembaruan");
    }
}

/// Two versions land as two different files, each named after its own release.
#[test]
fn jalur_installer_per_versi() {
    let (base, srv) = hantu();
    let benar = sidik(ISI.as_bytes());
    let url = format!("{base}setup");
    layani(
        srv,
        vec![
            rilis("v9.1.0", &[aset(Some(&setup_name("9.1.0")), Some(&url), Some(&format!("sha256:{benar}")))]),
            rilis("v9.2.0", &[aset(Some(&setup_name("9.2.0")), Some(&url), Some(&format!("sha256:{benar}")))]),
        ],
    );
    let dir = sementara("per-veri");
    let a = fetch(&check(&format!("{base}0"), &base).unwrap(), &dir).unwrap();
    let b = fetch(&check(&format!("{base}1"), &base).unwrap(), &dir).unwrap();
    assert_eq!(a.file_name().unwrap(), "Ozil_v9.1.0.exe");
    assert_eq!(b.file_name().unwrap(), "Ozil_v9.2.0.exe");
    assert_ne!(a, b);
    std::fs::remove_file(&a).unwrap();
    std::fs::remove_file(&b).unwrap();
    let _ = std::fs::remove_dir(&dir);
}
