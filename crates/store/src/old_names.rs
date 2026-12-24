//! The daily palettes of PickerHub 1.1 to 2.0.1-beta.2. Early versions archived only the Arabic name, so an
//! old library gets its English one from here.
const NAMES: [(&str, &str); 36] = [
    ("غابة بعد المطر", "Forest after rain"),
    ("شروق الصحراء", "Desert sunrise"),
    ("أعماق المحيط", "Ocean depths"),
    ("زهور الخريف", "Autumn blooms"),
    ("الجبال الجليدية", "Glacier peaks"),
    ("شاطئ عند الغروب", "Shore at sunset"),
    ("تربة الطين والنباتات البرية", "Clay and wild plants"),
    ("بستان الزيتون", "Olive grove"),
    ("حقل الخزامى", "Lavender field"),
    ("الشعاب المرجانية", "Coral reef"),
    ("طحلب وحجر", "Moss and stone"),
    ("واحة الليل", "Oasis at night"),
    ("بستان الرمّان", "Pomegranate orchard"),
    ("ضباب الصباح", "Morning mist"),
    ("وادي الحجر الرملي", "Sandstone canyon"),
    ("ظل النخيل", "Palm shade"),
    ("زعفران الفجر", "Saffron dawn"),
    ("صنوبر وثلج", "Pine and snow"),
    ("حقل القمح", "Wheat field"),
    ("صخر بركاني", "Volcanic rock"),
    ("البحيرة الفيروزية", "Turquoise lagoon"),
    ("شجرة التين", "Fig tree"),
    ("ليل الياسمين", "Jasmine night"),
    ("فخّار الطين", "Fired clay"),
    ("مرج الربيع", "Spring meadow"),
    ("بحر العاصفة", "Storm sea"),
    ("جبل الأرز", "Cedar mountain"),
    ("حديقة الورد", "Rose garden"),
    ("عسل وكهرمان", "Amber and honey"),
    ("الشفق القطبي", "Northern lights"),
    ("السبخة الملحية", "Salt flats"),
    ("غابة القرم", "Mangrove"),
    ("ريش الطاووس", "Peacock feather"),
    ("كثبان الليل", "Dunes at night"),
    ("بستان الحمضيات", "Citrus grove"),
    ("صدف اللؤلؤ", "Pearl shell"),
];

pub fn english(arabic: &str) -> Option<&'static str> {
    NAMES
        .iter()
        .find(|(name, _)| *name == arabic)
        .map(|(_, english)| *english)
}
