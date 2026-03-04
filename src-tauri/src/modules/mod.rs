pub mod browser;
pub mod search;
pub mod organizer;

pub use browser::{BrowserModule, Credentials};
pub use search::{SearchModule, FileInfo, SearchResult, SearchEngine, WebSearchResult};
pub use organizer::{OrganizerModule, FileItem, ClassificationResult, DuplicateGroup};

