use std::fs;
use std::io;
use std::path::Path;

use vedic_core::aadhaar::Aadhaar;
use vedic_core::dosasucana::Dosa;
use vedic_core::moolsutra::MoolSutra;
use vedic_core::mulya::Mulya;
use vedic_core::vastuni::Suchi;

pub fn register(vm: &mut Aadhaar) {
    vm.define_mool("कोश_पठनम्", MoolSutra(read_text));
    vm.define_mool("कोश_लेखनम्", MoolSutra(write_text));
    vm.define_mool("कोश_अस्तित्वम्", MoolSutra(exists));
    vm.define_mool("कोश_सूची", MoolSutra(list_directory));
    vm.define_mool("कोश_निर्माणम्", MoolSutra(create_directory));
    vm.define_mool("कोश_लोपः", MoolSutra(remove_file));
}

fn path_from<'a>(value: &'a str, vm: &Aadhaar) -> Result<&'a Path, Dosa> {
    if value.is_empty() || value.contains('\0') {
        return Err(vm.throw_dosa("कोशः: अमान्यः सञ्चिकामार्गः"));
    }
    Ok(Path::new(value))
}

fn path_arg(vm: &Aadhaar, from: usize) -> Result<&Path, Dosa> {
    match &vm.rashi[from..vm.rashi_len()] {
        [Mulya::Vakya(path)] => path_from(&path.s, vm),
        _ => Err(vm.throw_dosa("कोशः: एकः सञ्चिकामार्गः वाक्यरूपेण अपेक्षितः")),
    }
}

fn fs_error(vm: &Aadhaar, action: &str, path: &Path, error: io::Error) -> Dosa {
    vm.throw_dosa(&format!("कोशः: {action} ({}) — {error}", path.display()))
}

fn read_text(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let path = path_arg(vm, from)?;
    let text = fs::read_to_string(path).map_err(|error| fs_error(vm, "पठनम्", path, error))?;
    Ok(Mulya::Vakya(vm.gc.intern(text)))
}

fn write_text(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let [Mulya::Vakya(path), Mulya::Vakya(text)] = &vm.rashi[from..vm.rashi_len()] else {
        return Err(vm.throw_dosa("कोशः: सञ्चिकामार्गः पाठश्च वाक्यरूपेण अपेक्षितौ"));
    };
    let path = path_from(&path.s, vm)?;
    fs::write(path, &text.s).map_err(|error| fs_error(vm, "लेखनम्", path, error))?;
    Ok(Mulya::Na)
}

fn exists(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let path = path_arg(vm, from)?;
    let found = path
        .try_exists()
        .map_err(|error| fs_error(vm, "अस्तित्वपरीक्षा", path, error))?;
    Ok(Mulya::Tarka(found))
}

fn list_directory(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let path = path_arg(vm, from)?;
    let entries = fs::read_dir(path).map_err(|error| fs_error(vm, "सूचीकरणम्", path, error))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| fs_error(vm, "सूचीकरणम्", path, error))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| vm.throw_dosa("कोशः: नाम यूनिकोड्-वाक्यं नास्ति"))?;
        names.push(name);
    }
    names.sort_unstable();
    let values = names
        .into_iter()
        .map(|name| Mulya::Vakya(vm.gc.intern(name)))
        .collect();
    Ok(Mulya::Suchi(vm.gc.alloc(Suchi::new(values))))
}

fn create_directory(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let path = path_arg(vm, from)?;
    fs::create_dir_all(path).map_err(|error| fs_error(vm, "निर्माणम्", path, error))?;
    Ok(Mulya::Na)
}

fn remove_file(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let path = path_arg(vm, from)?;
    fs::remove_file(path).map_err(|error| fs_error(vm, "लोपः", path, error))?;
    Ok(Mulya::Na)
}
