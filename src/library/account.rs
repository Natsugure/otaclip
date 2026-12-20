use crate::library::SnsKind;

use thiserror::Error;

/// SNS上のアカウント。SNSの種類とアカウントの識別子で照合する。
/// 作者に紐付いたアカウントにも、ブックマークの投稿元アカウントにも使う。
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
