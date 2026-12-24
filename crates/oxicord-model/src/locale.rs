//! Languages (locales).

str_enum! {
    /// A language supported by Discord.
    ///
    /// Values from the `OpenAPI` spec (`AvailableLocalesEnum`) and the official docs (Locales in developers/reference.mdx).
    pub enum Locale {
        /// Arabic.
        Arabic = "ar",
        /// Bulgarian.
        Bulgarian = "bg",
        /// Czech.
        Czech = "cs",
        /// Danish.
        Danish = "da",
        /// German.
        German = "de",
        /// Greek.
        Greek = "el",
        /// English (United Kingdom).
        EnglishGb = "en-GB",
        /// English (United States).
        EnglishUs = "en-US",
        /// Spanish (Latin America).
        SpanishLatam = "es-419",
        /// Spanish (Spain).
        SpanishEs = "es-ES",
        /// Finnish.
        Finnish = "fi",
        /// French.
        French = "fr",
        /// Hebrew.
        Hebrew = "he",
        /// Hindi.
        Hindi = "hi",
        /// Croatian.
        Croatian = "hr",
        /// Hungarian.
        Hungarian = "hu",
        /// Indonesian.
        Indonesian = "id",
        /// Italian.
        Italian = "it",
        /// Japanese.
        Japanese = "ja",
        /// Korean.
        Korean = "ko",
        /// Lithuanian.
        Lithuanian = "lt",
        /// Dutch.
        Dutch = "nl",
        /// Norwegian.
        Norwegian = "no",
        /// Polish.
        Polish = "pl",
        /// Portuguese (Brazil).
        PortugueseBr = "pt-BR",
        /// Romanian.
        Romanian = "ro",
        /// Russian.
        Russian = "ru",
        /// Swedish.
        Swedish = "sv-SE",
        /// Thai.
        Thai = "th",
        /// Turkish.
        Turkish = "tr",
        /// Ukrainian.
        Ukrainian = "uk",
        /// Vietnamese.
        Vietnamese = "vi",
        /// Chinese (China).
        ChineseCn = "zh-CN",
        /// Chinese (Taiwan).
        ChineseTw = "zh-TW",
    }
}
