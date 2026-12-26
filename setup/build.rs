fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=../assets/ozil.ico");
    println!("cargo:rerun-if-changed=../dist/Ozil.exe");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../assets/ozil.ico");
    let app = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../dist/Ozil.exe");
    assert!(app.exists(), "dist/Ozil.exe is missing: use build.ps1");
    res.append_rc_content(&format!("1 RCDATA \"{}\"", app.display().to_string().replace('\\', "/")));
    res.set("ProductName", "Özil");
    res.set("FileDescription", "Özil Setup");
    res.set("CompanyName", "11Dowski");
    res.set("LegalCopyright", "Copyright (C) 2026 Madriztra. MIT License. Personal build by 11Dowski.");
    // The file that build.ps1 writes carries the version in its name; the record inside the file says the same.
    res.set("OriginalFilename", &format!("Ozil_v{}.exe", env!("CARGO_PKG_VERSION")));
    // Without this manifest Windows assumes that "setup" needs admin rights; Özil installs per user. The
    // supportedOS list also strengthens the file's identity, so that it is less easily misjudged.
    res.set_manifest(
        r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
<supportedOS Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}"/>
<supportedOS Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}"/>
<supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>
<supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
</application></compatibility></assembly>"#,
    );
    res.compile().expect("gagal menanam resource ke exe");
}
