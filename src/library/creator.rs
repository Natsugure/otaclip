use crate::library::Account;

use thiserror::Error;
use uuid::Uuid;

const MAX_CREATOR_NAME_LENGTH: usize = 50;

#[derive(Debug)]
pub struct Creator {
    id: CreatorId,
    name: CreatorName,
    accounts: Vec<Account>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatorId(Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatorName(String);

impl Creator {
    pub fn create(name: CreatorName, accounts: Vec<Account>) -> Result<Self, CreatorError> {
        let mut creator = Self {
            id: CreatorId::new(),
            name,
            accounts: Vec::new(),
        };
        for account in accounts {
            creator.add_account(account)?;
        }
        Ok(creator)
    }

    pub fn reconstruct(id: CreatorId, name: CreatorName, accounts: Vec<Account>) -> Self {
        Self { id, name, accounts }
    }

    pub fn id(&self) -> &CreatorId {
        &self.id
    }

    pub fn name(&self) -> &CreatorName {
        &self.name
    }

    pub fn accounts(&self) -> &Vec<Account> {
        &self.accounts
    }

    pub fn add_account(&mut self, account: Account) -> Result<(), CreatorError> {
        // 作者内で同じSNSの種類かつ同じ識別名のアカウントは持てない
        // TODO: ユビキタス言語の制約は「1つのアカウントは1人の作者にだけ属する」（アプリ全体で一意）。
        //       集約の外での照合が要るので、リポジトリを作るときに「アカウントを追加する」のドメインサービス実装時に判定を追加する
        if self.accounts.contains(&account) {
            return Err(CreatorError::DuplicateAccount);
        }
        self.accounts.push(account);
        Ok(())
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

#[derive(Debug, PartialEq, Eq, Error)]
pub enum CreatorError {
    #[error("同じ作者が重複したアカウントは持てません")]
    DuplicateAccount,
}

#[cfg(test)]
#[allow(non_snake_case)]
mod test {
    use super::*;
    use crate::library::SnsKind;

    fn x_account(handle: &str) -> Account {
        Account::new(handle.to_string(), SnsKind::X).unwrap()
    }

    fn pixiv_account(handle: &str) -> Account {
        Account::new(handle.to_string(), SnsKind::Pixiv).unwrap()
    }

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

    fn name(s: &str) -> CreatorName {
        CreatorName::new(s.to_string()).unwrap()
    }

    #[test]
    fn アカウントが0個の作者を作成できる() {
        let creator = Creator::create(name("作者名"), Vec::new())
            .expect("アカウント0個の作者は作成できるはず");
        assert!(creator.accounts().is_empty());
    }

    #[test]
    fn 作者が同じサービスの異なる識別名のアカウントを複数持つことができる() {
        let accounts = vec![x_account("aaa_main"), x_account("aaa_sub")];
        assert!(Creator::create(name("作者名"), accounts).is_ok());
    }

    #[test]
    fn 作者が同じサービスかつ同じ識別名のアカウントを持つことはできない() {
        let accounts = vec![x_account("aaa"), x_account("aaa")];
        assert_eq!(
            Creator::create(name("作者名"), accounts).err(),
            Some(CreatorError::DuplicateAccount)
        );
    }

    #[test]
    fn 作者は複数のサービスのアカウントを持つことができる() {
        let accounts = vec![x_account("aaa"), pixiv_account("aaa")];
        assert!(Creator::create(name("作者名"), accounts).is_ok());
    }
}
