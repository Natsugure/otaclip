use thiserror::Error;
use uuid::Uuid;

const MAX_CREATOR_NAME_LENGTH: usize = 50;

#[derive(Debug)]
pub struct Creator {
    id: CreatorId,
    name: CreatorName,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatorId(Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatorName(String);

impl Creator {
    pub fn create(name: CreatorName) -> Self {
        Self {
            id: CreatorId::new(),
            name,
        }
    }

    pub fn reconstruct(id: CreatorId, name: CreatorName) -> Self {
        Self { id, name }
    }

    pub fn id(&self) -> &CreatorId {
        &self.id
    }

    pub fn name(&self) -> &CreatorName {
        &self.name
    }
}

impl CreatorId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }
}

impl CreatorName {
    pub fn new(name: String) -> Result<Self, CreatorNameError> {
        if name.trim().is_empty() {
            return Err(CreatorNameError::EmptyName);
        }
        if name.chars().count() > MAX_CREATOR_NAME_LENGTH {
            return Err(CreatorNameError::NameTooLong);
        }

        Ok(Self(name))
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum CreatorNameError {
    #[error("作者名は空ではいけません")]
    EmptyName,

    #[error("作者名は50文字以内である必要があります")]
    NameTooLong,
}

#[cfg(test)]
#[allow(non_snake_case)]
mod test {
    use super::*;

    #[test]
    fn 作者名は空だとエラーになる() {
        assert_eq!(
            CreatorName::new("".to_string()),
            Err(CreatorNameError::EmptyName)
        );
    }

    #[test]
    fn 作者名は50文字を超えられない() {
        assert_eq!(
            CreatorName::new("a".repeat(MAX_CREATOR_NAME_LENGTH + 1)),
            Err(CreatorNameError::NameTooLong)
        );
    }

    #[test]
    fn 日本語の50文字の作者名が作成できる() {
        assert!(CreatorName::new("あ".repeat(MAX_CREATOR_NAME_LENGTH)).is_ok());
    }
}
