use std::env;
use std::process::Command;

use vedic_core::aadhaar::Aadhaar;
use vedic_core::dosasucana::Dosa;
use vedic_core::moolsutra::MoolSutra;
use vedic_core::mulya::Mulya;
use vedic_core::vastuni::Suchi;

pub fn register(vm: &mut Aadhaar) {
    vm.define_mool("तन्त्र_तर्काः", MoolSutra(arguments));
    vm.define_mool("तन्त्र_आदेशः", MoolSutra(run_command));
    vm.define_mool("तन्त्र_परिवेशः", MoolSutra(environment));
}

fn arguments(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    if vm.rashi_len() != from {
        return Err(vm.throw_dosa("तन्त्रः: तर्कसूत्रं निवेशं न स्वीकरोति"));
    }
    // The first two entries are the CLI executable and the script or REPL option.
    let args = env::args()
        .skip(2)
        .map(|arg| Mulya::Vakya(vm.gc.intern(arg)))
        .collect();
    Ok(Mulya::Suchi(vm.gc.alloc(Suchi::new(args))))
}

fn run_command(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let [Mulya::Suchi(parts)] = &vm.rashi[from..vm.rashi_len()] else {
        return Err(vm.throw_dosa("तन्त्रः: आदेशाय पदानां सूची अपेक्षिता"));
    };
    let Some((Mulya::Vakya(program), args)) = parts.mulyas.split_first() else {
        return Err(vm.throw_dosa("तन्त्रः: प्रथमं कार्यक्रमस्य नाम वाक्यरूपेण अपेक्षितम्"));
    };
    if program.s.is_empty() || program.s.contains('\0') {
        return Err(vm.throw_dosa("तन्त्रः: अमान्यं कार्यक्रमनाम"));
    }
    let mut command = Command::new(&program.s);
    for arg in args {
        match arg {
            Mulya::Vakya(text) if !text.s.contains('\0') => command.arg(&text.s),
            _ => return Err(vm.throw_dosa("तन्त्रः: आदेशपदानि वाक्यरूपेण अपेक्षितानि")),
        };
    }
    let status = command
        .status()
        .map_err(|error| vm.throw_dosa(&format!("तन्त्रः: आदेशः आरब्धुं न शक्यते — {error}")))?;
    Ok(status
        .code()
        .map_or(Mulya::Na, |code| Mulya::Ank(f64::from(code))))
}

fn environment(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let [Mulya::Vakya(name)] = &vm.rashi[from..vm.rashi_len()] else {
        return Err(vm.throw_dosa("तन्त्रः: परिवेशचरस्य नाम वाक्यरूपेण अपेक्षितम्"));
    };
    if name.s.is_empty() || name.s.contains(['\0', '=']) {
        return Err(vm.throw_dosa("तन्त्रः: अमान्यं परिवेशचरनाम"));
    }
    match env::var(&name.s) {
        Ok(value) => Ok(Mulya::Vakya(vm.gc.intern(value))),
        Err(env::VarError::NotPresent) => Ok(Mulya::Na),
        Err(env::VarError::NotUnicode(_)) => {
            Err(vm.throw_dosa("तन्त्रः: परिवेशमूल्यं यूनिकोड्-वाक्यं नास्ति"))
        }
    }
}
