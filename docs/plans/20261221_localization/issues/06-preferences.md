# 06　儲存偏好與解析語系

[實作計畫](../spec.md) · 待實作 · 前置為 [04](04-catalog.md)

## 工作

- [ ] 分開表示持久化選擇與實際顯示語系。實作純函式解析[規格表](../spec.md)的五個值及 `auto`，正規化大小寫、連字號、底線、編碼與修飾後綴。明示的 Hans、Hant 優先於地區。
- [ ] 用 `Preferences { appearance, language }` 沿用 [appearance.ini](../../../../src/appearance.rs) 的原子寫入。舊檔、空值及未知設定值按 `auto` 處理。讀取時不主動改寫。外觀套用、重設及縮放快捷鍵一律保存完整偏好。

## 測試與驗收

- [ ] 表格測試 `zh_TW.UTF-8`、`zh-Hant-CN`、`zh-Hans-TW`、港澳、新加坡、`ja_JP`、`ko-KR`、`en-US`、`zh`、`C`、`POSIX`、空清單與多筆偏好。手動值不受系統來源影響。
- [ ] 往返測試舊四行檔、六種選擇、損壞欄位、無設定目錄和寫入失敗。取消不寫入，Reset、Ctrl+0 保留語言，`auto` 不固化為當次語系。
