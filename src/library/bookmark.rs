use crate::library::SnsKind;

use thiserror::Error;
use uuid::Uuid;

pub enum BookmarkStatus {
    AwaitingInfoBookmark,
    AwaitingImagesBookmark,
    CompleteBookmark,
    UnavailableBookmark,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostRef {
    id: PostId,
    kind: SnsKind,
}

impl PostRef {
    fn new(id: String, kind: SnsKind) -> Result<Self, PostIdError> {
        let id = PostId::new(id, &kind)?;
        Ok(Self { id, kind })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostId(String);

impl PostId {
    fn new(id: String, kind: &SnsKind) -> Result<Self, PostIdError> {
        match kind {
            SnsKind::X | SnsKind::Pixiv => {
                // X の投稿IDも pixiv の投稿IDも数字だけ
                if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
                    return Err(PostIdError::InvalidId);
                }
            }
        }
        Ok(Self(id))
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum PostIdError {
    #[error("不正な投稿IDです")]
    InvalidId,
}

#[cfg(test)]
#[allow(non_snake_case)]
mod test {
    use super::*;

    fn x_post_ref(id: &str) -> PostRef {
        PostRef::new(id.to_string(), SnsKind::X).unwrap()
    }

    fn pixiv_post_ref(id: &str) -> PostRef {
        PostRef::new(id.to_string(), SnsKind::Pixiv).unwrap()
    }
}
