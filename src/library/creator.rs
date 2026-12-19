use crate::library::SnsKind;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    handle: AccountHandle,
    sns_kind: SnsKind,
}

impl Account {
    pub fn new(handle: String, sns_kind: SnsKind) -> Result<Self, AccountHandleError> {
        let handle = AccountHandle::new(handle, &sns_kind)?;
        Ok(Self { handle, sns_kind })
    }

    pub fn handle(&self) -> &AccountHandle {
        &self.handle
    }

    pub fn sns_kind(&self) -> &SnsKind {
        &self.sns_kind
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountHandle(String);

impl AccountHandle {
    fn new(handle: String, sns_kind: &SnsKind) -> Result<Self, AccountHandleError> {
        match sns_kind {
            SnsKind::X => {
                if handle.len() < 1 || handle.len() > 15 {
                    return Err(AccountHandleError::InvalidHandle);
                }
                if handle
                    .chars()
                    .any(|c| !c.is_ascii_alphanumeric() && c != '_')
                {
                    return Err(AccountHandleError::InvalidHandle);
                }
            }
            SnsKind::Pixiv => {
                // TODO: 取得できる識別子がわかったら規則を追加する
                if handle.trim().is_empty() {
                    return Err(AccountHandleError::InvalidHandle);
                }
            }
        }
        Ok(Self(handle))
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum AccountHandleError {
    #[error("アカウント識別子が不正です")]
    InvalidHandle,
}

#[cfg(test)]
#[allow(non_snake_case)]
mod test {
    use super::*;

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

    #[test]
    fn Xのユーザー名は英数字とアンダースコアからなる3から15文字なら作成できる() {
        let max = "a".repeat(15);
        let cases = [
            "abc",
            max.as_str(),
            "ABC",
            "123",
            "a_b",
            "ab", // 現行のXの規則ではユーザー名が3文字以上だが、古い規則で作られたユーザー名には2文字以下が存在する
            "___",
            "Ab_9",
        ];
        for h in cases {
            let result = Account::new(h.to_string(), SnsKind::X);
            assert!(result.is_ok(), "有効なはずが通らなかった: {h:?}");
        }
    }

    #[test]
    fn Xのユーザー名は規則に反するとエラーになる() {
        let over = "a".repeat(16);
        let cases = ["", over.as_str(), "-", "ab-", "あいう", "ａｂｃ", "abé"];
        for h in cases {
            let result = Account::new(h.to_string(), SnsKind::X);
            assert_eq!(
                result,
                Err(AccountHandleError::InvalidHandle),
                "無効なはずが通った: {h:?}"
            )
        }
    }

    #[test]
    fn Pixivのアカウントの識別子は空でなければ作成できる() {
        let cases = ["a", "12345678", "あいう", "a-b.c@d"];
        for h in cases {
            let result = Account::new(h.to_string(), SnsKind::Pixiv);
            assert!(result.is_ok(), "有効なはずが通らなかった: {h:?}")
        }
    }

    #[test]
    fn Pixivのアカウント識別は空だとエラーになる() {
        let cases = ["", " "];
        for h in cases {
            let result = Account::new(h.to_string(), SnsKind::Pixiv);
            assert_eq!(
                result,
                Err(AccountHandleError::InvalidHandle),
                "無効なはずが通った: {h:?}"
            )
        }
    }
}
