//! 言語 (ロケール)。

str_enum! {
    /// Discord が対応している言語。
    ///
    /// 値は公式の仕様 (`AvailableLocalesEnum`) と公式ドキュメント (developers/reference.mdx の Locales) から。
    pub enum Locale {
        /// アラビア語。
        Arabic = "ar",
        /// ブルガリア語。
        Bulgarian = "bg",
        /// チェコ語。
        Czech = "cs",
        /// デンマーク語。
        Danish = "da",
        /// ドイツ語。
        German = "de",
        /// ギリシャ語。
        Greek = "el",
        /// 英語 (イギリス)。
        EnglishGb = "en-GB",
        /// 英語 (アメリカ)。
        EnglishUs = "en-US",
        /// スペイン語 (中南米)。
        SpanishLatam = "es-419",
        /// スペイン語 (スペイン)。
        SpanishEs = "es-ES",
        /// フィンランド語。
        Finnish = "fi",
        /// フランス語。
        French = "fr",
        /// ヘブライ語。
        Hebrew = "he",
        /// ヒンディー語。
        Hindi = "hi",
        /// クロアチア語。
        Croatian = "hr",
        /// ハンガリー語。
        Hungarian = "hu",
        /// インドネシア語。
        Indonesian = "id",
        /// イタリア語。
        Italian = "it",
        /// 日本語。
        Japanese = "ja",
        /// 韓国語。
        Korean = "ko",
        /// リトアニア語。
        Lithuanian = "lt",
        /// オランダ語。
        Dutch = "nl",
        /// ノルウェー語。
        Norwegian = "no",
        /// ポーランド語。
        Polish = "pl",
        /// ポルトガル語 (ブラジル)。
        PortugueseBr = "pt-BR",
        /// ルーマニア語。
        Romanian = "ro",
        /// ロシア語。
        Russian = "ru",
        /// スウェーデン語。
        Swedish = "sv-SE",
        /// タイ語。
        Thai = "th",
        /// トルコ語。
        Turkish = "tr",
        /// ウクライナ語。
        Ukrainian = "uk",
        /// ベトナム語。
        Vietnamese = "vi",
        /// 中国語 (中国)。
        ChineseCn = "zh-CN",
        /// 中国語 (台湾)。
        ChineseTw = "zh-TW",
    }
}
