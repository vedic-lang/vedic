use regex::Regex;

use vedic_core::aadhaar::Aadhaar;
use vedic_core::dosasucana::Dosa;
use vedic_core::moolsutra::MoolSutra;
use vedic_core::mulya::Mulya;
use vedic_core::vastuni::Suchi;

pub fn register(vm: &mut Aadhaar) {
    vm.define_mool("अक्षर_विभाजनम्", MoolSutra(split));
    vm.define_mool("अक्षर_परिवर्तनम्", MoolSutra(replace));
    vm.define_mool("अक्षर_अन्वेषणम्", MoolSutra(search));
}

fn split(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let [Mulya::Vakya(text), Mulya::Vakya(separator)] = &vm.rashi[from..vm.rashi_len()] else {
        return Err(vm.throw_dosa("विभाजनम्: पाठः विभाजकश्च वाक्यरूपेण अपेक्षितौ"));
    };
    // Interning through Gc does not trigger collection while the result list is assembled.
    let values = if separator.s.is_empty() {
        text.s
            .chars()
            .map(|character| Mulya::Vakya(vm.gc.intern(character.to_string())))
            .collect()
    } else {
        text.s
            .split(separator.s.as_str())
            .map(|piece| Mulya::Vakya(vm.gc.intern(piece.to_owned())))
            .collect()
    };
    Ok(Mulya::Suchi(vm.gc.alloc(Suchi::new(values))))
}

fn replace(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let [Mulya::Vakya(text), Mulya::Vakya(old), Mulya::Vakya(new)] =
        &vm.rashi[from..vm.rashi_len()]
    else {
        return Err(vm.throw_dosa("परिवर्तनम्: त्रीणि वाक्यानि अपेक्षितानि"));
    };
    let result = text.s.replace(old.s.as_str(), &new.s);
    Ok(Mulya::Vakya(vm.gc.intern(result)))
}

fn search(vm: &mut Aadhaar, from: usize) -> Result<Mulya, Dosa> {
    let [Mulya::Vakya(pattern), Mulya::Vakya(text)] = &vm.rashi[from..vm.rashi_len()] else {
        return Err(vm.throw_dosa("अन्वेषणम्: प्रतिरूपं पाठश्च वाक्यरूपेण अपेक्षितौ"));
    };
    let regex = Regex::new(&pattern.s)
        .map_err(|error| vm.throw_dosa(&format!("अन्वेषणम्: अमान्यं प्रतिरूपम् — {error}")))?;
    Ok(regex.find(&text.s).map_or(Mulya::Na, |matched| {
        Mulya::Vakya(vm.gc.intern(matched.as_str().to_owned()))
    }))
}
