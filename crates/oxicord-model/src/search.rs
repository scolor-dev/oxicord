//! Search sort orders (queries for message search and thread search).

str_enum! {
    /// How message search results are sorted.
    pub enum SortingMode {
        /// By relevance, highest first.
        Relevance = "relevance",
        /// By time.
        Timestamp = "timestamp",
    }
}

str_enum! {
    /// The direction of search results.
    pub enum SortingOrder {
        /// Ascending.
        Asc = "asc",
        /// Descending.
        Desc = "desc",
    }
}

str_enum! {
    /// How thread search results are sorted.
    pub enum ThreadSortingMode {
        /// By relevance, highest first.
        Relevance = "relevance",
        /// By creation time.
        CreationTime = "creation_time",
        /// By the time of the last message.
        LastMessageTime = "last_message_time",
        /// By archive time.
        ArchiveTime = "archive_time",
    }
}
