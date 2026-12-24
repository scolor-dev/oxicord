//! 検索の並べ方 (メッセージの検索とスレッドの検索のクエリ)。

str_enum! {
    /// メッセージの検索結果の並べ方。
    pub enum SortingMode {
        /// 関連の高い順。
        Relevance = "relevance",
        /// 時刻の順。
        Timestamp = "timestamp",
    }
}

str_enum! {
    /// 検索結果の向き。
    pub enum SortingOrder {
        /// 昇順。
        Asc = "asc",
        /// 降順。
        Desc = "desc",
    }
}

str_enum! {
    /// スレッドの検索結果の並べ方。
    pub enum ThreadSortingMode {
        /// 関連の高い順。
        Relevance = "relevance",
        /// 作られた時刻の順。
        CreationTime = "creation_time",
        /// 最後のメッセージの時刻の順。
        LastMessageTime = "last_message_time",
        /// アーカイブされた時刻の順。
        ArchiveTime = "archive_time",
    }
}
