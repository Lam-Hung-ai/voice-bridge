//! Từ khóa nhận nút trên trang chat, gửi thêm cho extension.
//!
//! Extension có sẵn tiếng Việt, Anh, Trung. Danh sách ở đây nằm trong ứng dụng, nên trang đổi nhãn nút, hoặc người dùng để trang ở ngôn ngữ
//! khác, thì chỉ cần bản ứng dụng mới, không phải đợi Chrome Web Store duyệt.
//!
//! Extension so nguyên văn, không phân biệt hoa thường, và luôn áp dụng thêm các chốt chặn của chính nó: từ sai ở đây làm không tìm thấy
//! nút, chứ không làm bấm nhầm nút gửi.

/// Tên là một phần của contract với `ext/page.js`.
pub const WORDS: [(&str, &[&str]); 6] = [
    ("dictate", DICTATE),
    ("stop", STOP),
    ("done", DONE),
    ("cancel", CANCEL),
    ("send", SEND),
    ("voiceChat", VOICE_CHAT),
];

// Đức, Pháp, Tây Ban Nha, Bồ Đào Nha, Ý, Nga, Nhật, Hàn, Indonesia. Dịch theo từ điển, chưa đối chiếu với trang thật nào.
const DICTATE: &[&str] = &[
    "diktat",
    "diktier",
    "mikrofon",
    "dictée",
    "dicter",
    "dictado",
    "dictar",
    "micrófono",
    "ditado",
    "ditar",
    "microfone",
    "dettatura",
    "microfono",
    "диктов",
    "микрофон",
    "音声入力",
    "マイク",
    "받아쓰기",
    "음성 입력",
    "마이크",
    "dikte",
];
const STOP: &[&str] = &[
    "beenden",
    "stopp",
    "arrêter",
    "detener",
    "parar",
    "interrompi",
    "остановить",
    "終了",
    "중지",
    "정지",
    "berhenti",
];
const DONE: &[&str] = &[
    "fertig",
    "terminer",
    "valider",
    "listo",
    "aceptar",
    "concluir",
    "conferma",
    "готово",
    "完了",
    "완료",
    "selesai",
];
const CANCEL: &[&str] = &[
    "abbrechen",
    "verwerfen",
    "annuler",
    "supprimer",
    "descartar",
    "annulla",
    "отмен",
    "キャンセル",
    "취소",
    "batal",
];
const SEND: &[&str] = &[
    "senden",
    "envoyer",
    "enviar",
    "invia",
    "отправ",
    "送信",
    "보내기",
    "kirim",
];
/// Trò chuyện bằng giọng nói: mô hình trả lời, không phải đọc chính tả.
const VOICE_CHAT: &[&str] = &[
    "sprachmodus",
    "mode vocal",
    "modo de voz",
    "modalità vocale",
    "голосовой режим",
    "音声モード",
    "음성 모드",
    "mode suara",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Extension bỏ qua từ quá ngắn, vì chúng khớp với gần như mọi nút.
    #[test]
    fn every_word_is_long_enough_to_mean_something() {
        for (kind, words) in WORDS {
            for word in words {
                let least = if word.is_ascii() { 4 } else { 2 };
                assert!(word.chars().count() >= least, "{kind}: {word}");
                assert_eq!(word.to_lowercase(), **word, "extension so bằng chữ thường");
                assert_eq!(word.trim(), *word);
            }
        }
    }
}
