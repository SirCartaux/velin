//! Griffformen, wie Gitarristen sie wirklich greifen. Jede ist so notiert,
//! wie sie am Sattel liegt, und wandert von dort über das Griffbrett. Zu
//! welchem Akkord eine Form in einer Lage gehört, ergibt sich aus den Tönen.

/// Abstände der Saiten, für die diese Formen gelten. Eine einen Halbton
/// tiefer gestimmte Gitarre behält sie.
pub const TUNED: [u8; 5] = [5, 5, 5, 4, 5];

/// Bünde je Saite von der tiefsten zur höchsten.
pub const SHAPES: &[&str] = &[
    // Dur
    "022100", "x02220", "xx0232", "x32010", "320003", "320033", "x32013", "332010", "032010",
    "133211", "x02225", "xx0235", "xx2100", "xx222x", "xx201x", "xx210x", "x3201x", "022xxx",
    // Moll
    "022000", "x02210", "xx0231", "133111", "310033", "x310xx", "x0221x", "xx2000", "xx221x",
    "xx1003", "xx200x", "xx3111",
    // Dreiklänge auf den hohen Saiten, für das Spiel über einem Bass
    "xxx100", "xxx232", "xxx220", "xxx010", "xxx000", "xxx231", "xxx210", "xxx003",
    // Dominantseptakkorde
    "020100", "020130", "022130", "x02020", "x02223", "xx0212", "x32310", "x3231x", "320001",
    "x21202", "131211", "0x010x", "0x0100", "x0202x", "x20102", // Große Septime
    "021100", "x02120", "xx0222", "x32000", "320002", "0x110x", "0x1100", "x0212x", "x3200x",
    "132211", "xx2444", // Mollseptakkorde
    "020000", "022030", "020030", "x02010", "x02213", "xx0211", "131111", "0x000x", "0x0000",
    "x0201x", "x20232", // Moll mit großer Septime
    "021000", "x02110", "xx0221", "0x100x", "x0211x", // Sexten
    "022120", "x02222", "xx0202", "1x021x", "x3221x", "320000", "022020", "x02212", "xx0201",
    "1x011x", "x31213", "x2112x", "x21122", "0x2122", "x2002x", // Vorhalte
    "022200", "x02230", "xx0233", "x33011", "330013", "133311", "x02200", "xx0230", "x30013",
    "300033", "024400", "x3301x", "300233", // Septakkorde mit Vorhalt
    "020200", "x02030", "x02233", "xx0213", "0x020x", "0x0200", "x33311", "330011", "x0203x",
    // Nonen und mehr
    "x21222", "x2122x", "020102", "x2121x", "x21212", "x2123x", "020133", "076780", "xx1213",
    "x2132x", "021102", "xx2132", "x32030", "x32033", "024100", "x02420", "020002", "x2022x",
    "x20222", "x02413", "024000", "xx0210", "x30243", "x00000", "x2222x", "x22222", "2x220x",
    "2x2200", "x0001x", "020202", "x20220", "xx0010", "0x012x", "0x0122", "020120", "x2124x",
    "x21224", "0x112x", "x02022", "0x0102", "x21244", "x2324x", "x2133x",
    // Vermindert und halbvermindert
    "x0121x", "xx0131", "0120xx", "012xxx", "xx0101", "x1202x", "1x010x", "x2313x", "xx0111",
    "x0101x", "1x110x", "010030", "x20200", "x2323x", "0120x0",
    // Übermäßig und veränderte Quinten
    "x3211x", "x32110", "xx0332", "xxx110", "032110", "xx211x", "0x011x", "0x0110", "1x120x",
    "x0102x", "1x121x", "x0302x", "020110", "xx0312", "xx0112", // Powerchords
    "02xxxx", "x02xxx", "xx02xx", "xxx03x", "x022xx", "xx023x", "x0225x",
    // Akkorde mit eigenem Basston
    "200232", "2x0232", "x20033", "x20003", "3x2210", "x33211", "x42220", "x00232", "x22010",
    "x00220", "002220", "400232", "x32210", "302210", "2x2210", "422100", "x22100", "3x0232",
    "x30232", "220003", "x40232", "xx3211", "x02232", "xx4232", "3x3211", "102220", "x12333",
    "322000", "x22000", "322010", "x10231", "x30231", "300231", "2x0002",
];
