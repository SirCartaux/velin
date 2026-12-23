use serde_json::{from_value, json, to_value};
use velin_model::{
    Dots, MeterGroup, NoteValue, TimeSignature, TupletRatio, VoiceMask, VoiceNumber,
};

#[test]
fn decoding_respects_constructor_ranges() {
    for value in 0..=u8::MAX {
        assert_eq!(
            from_value::<Dots>(json!(value)).is_ok(),
            Dots::new(value).is_ok()
        );
        assert_eq!(
            from_value::<VoiceNumber>(json!(value)).is_ok(),
            VoiceNumber::new(value).is_ok()
        );
        assert_eq!(
            from_value::<VoiceMask>(json!(value)).is_ok(),
            VoiceMask::new(value).is_ok()
        );
    }
    for value in i8::MIN..=i8::MAX {
        assert_eq!(
            from_value::<NoteValue>(json!(value)).is_ok(),
            NoteValue::new(value).is_ok()
        );
    }
}

#[test]
fn reject_inconsistent_tuplet_factor() {
    let ratio = TupletRatio::new(2, 3).unwrap();
    let mut data = to_value(ratio).unwrap();
    assert_eq!(from_value::<TupletRatio>(data.clone()).unwrap(), ratio);
    data["actual"] = json!(5);
    assert!(from_value::<TupletRatio>(data).is_err());
}

#[test]
fn reject_inconsistent_meter_totals() {
    let sig = TimeSignature::from_pairs(&[(2, 8), (2, 8), (3, 8)]).unwrap();
    let mut data = to_value(&sig).unwrap();
    assert_eq!(from_value::<TimeSignature>(data.clone()).unwrap(), sig);
    data["groups"][0]["count"] = json!(1);
    assert!(from_value::<MeterGroup>(data["groups"][0].clone()).is_err());
    let mut data = to_value(sig).unwrap();
    data["groups"].as_array_mut().unwrap().pop();
    assert!(from_value::<TimeSignature>(data).is_err());
}
