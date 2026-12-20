use thiserror::Error;
use uuid::Uuid;

const MAX_LEN: usize = 64;

#[derive(Debug)]
pub struct Tag {
    id: TagId,
    name: TagName,
}

impl Tag {
    pub fn create(name: TagName) -> Self {
        Self {
            id: TagId::new(),
            name,
        }
    }

    pub fn reconstruct(id: TagId, name: TagName) -> Self {
        Self { id, name }
    }

    pub fn id(&self) -> &TagId {
        &self.id
    }

    pub fn name(&self) -> &TagName {
        &self.name
    }

    pub fn rename(&mut self, name: TagName) {
        self.name = name;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagId(Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagName(String);

impl TagId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }
}

impl TagName {
    pub fn new(name: String) -> Result<Self, TagNameError> {
        if name.is_empty() {
            return Err(TagNameError::Empty);
        }
        if name.chars().count() > MAX_LEN {
            return Err(TagNameError::TooLong(name.chars().count()));
        }

        // 先頭・末尾の空白は許容しない
        if name.trim() != name {
            return Err(TagNameError::InvalidWhitespace);
        }
        let chars: Vec<char> = name.chars().collect();

        // 連続する空白は半角・全角ともに許容しない
        let has_consecutive = chars
            .windows(2)
            .any(|w| w[0].is_whitespace() && w[1].is_whitespace());
        if has_consecutive {
            return Err(TagNameError::InvalidWhitespace);
        }

        Ok(Self(name))
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum TagNameError {
    #[error("タグの名前は空にできません")]
    Empty,

    #[error("タグ名は64文字以内にしてください（{0}文字）")]
    TooLong(usize),

    #[error("タグ名の先頭・末尾に空白を挿入したり、連続して空白を挿入したりできません")]
    InvalidWhitespace,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn タグ名を空欄にできない() {
        assert_eq!(TagName::new("".to_string()), Err(TagNameError::Empty));
    }

    #[test]
    fn タグ名が64文字を超えられない() {
        assert_eq!(
            TagName::new("a".repeat(MAX_LEN + 1)),
            Err(TagNameError::TooLong(65))
        );
    }

    #[test]
    fn 日本語の64文字のタグ名が作成できる() {
        assert!(TagName::new("あ".repeat(MAX_LEN)).is_ok());
    }

    #[test]
    fn タグ名は64文字ちょうどなら作成できる() {
        assert!(TagName::new("a".repeat(MAX_LEN)).is_ok());
    }

    #[test]
    fn タグ名に先頭の半角空白を許容しない() {
        assert_eq!(
            TagName::new(" タグの名前".to_string()),
            Err(TagNameError::InvalidWhitespace)
        );
    }

    #[test]
    fn タグ名に末尾の空白を許容しない() {
        assert_eq!(
            TagName::new("タグの名前 ".to_string()),
            Err(TagNameError::InvalidWhitespace)
        );
    }

    #[test]
    fn タグ名の先頭の全角空白を許容しない() {
        assert_eq!(
            TagName::new("　タグの名前".to_string()),
            Err(TagNameError::InvalidWhitespace)
        );
    }

    #[test]
    fn タグ名に連続した半角空白を許容しない() {
        assert_eq!(
            TagName::new("タグの  名前".to_string()),
            Err(TagNameError::InvalidWhitespace)
        );
    }

    #[test]
    fn タグ名に半角・空白が混在した連続空白を許容しない() {
        assert_eq!(
            TagName::new("タグの 　名前".to_string()),
            Err(TagNameError::InvalidWhitespace)
        );
    }

    #[test]
    fn 空白だけのタグ名を作成できない() {
        assert_eq!(
            TagName::new(" ".to_string()),
            Err(TagNameError::InvalidWhitespace)
        );
    }

    #[test]
    fn タグ名に単体の空白を含む場合では作成できる() {
        assert!(TagName::new("DEATH NOTE".to_string()).is_ok())
    }
}
