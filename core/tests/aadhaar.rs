use vedic_core::aadhaar::Aadhaar;
use vedic_core::fetchsource::Sourcecode;

fn line(code: &str) -> Sourcecode<'static> {
    Sourcecode {
        code: code.to_owned(),
        path: "script",
    }
}

#[test]
fn repeated_top_level_runs_leave_the_rashi_empty() {
    let mut aadhaar = Aadhaar::new();
    aadhaar.prarambha();

    for _ in 0..3 {
        assert!(aadhaar.vyakhyati(line("मान क = १;")).is_ok());
    }
    assert_eq!(aadhaar.rashi_len(), 0);

    assert!(aadhaar.vyakhyati(line("वद(अज्ञात);")).is_err());
    assert_eq!(aadhaar.rashi_len(), 0);
}

#[test]
fn vyakhyati_works_without_an_explicit_prarambha() {
    let mut aadhaar = Aadhaar::new();

    assert!(aadhaar.vyakhyati(line("वद(कुल([१, २]));")).is_ok());
    assert_eq!(aadhaar.rashi_len(), 0);
}

#[test]
fn vyakhyati_works_after_the_aadhaar_is_moved() {
    let mut aadhaar = Aadhaar::new();
    aadhaar.prarambha();
    assert!(aadhaar.vyakhyati(line("मान क = २;")).is_ok());

    let mut moved = Box::new(aadhaar);
    assert!(moved.vyakhyati(line("वद(क * ३);")).is_ok());
    assert_eq!(moved.rashi_len(), 0);
}
