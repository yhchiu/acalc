# 發布 GitHub Release

[acalc](../README.zh-TW.md) · [English](releasing.md)

## 設定版本

修改 [Cargo.toml](../Cargo.toml) 的 `package.version`。版本號由三個介於 0 到 65535 的整數組成，例如 `1.0.0`。執行 `cargo check` 更新鎖定檔，完成[測試](testing.zh-TW.md)後，將版本與鎖定檔的變更一起提交。

## 在本機檢查發行檔

在 Linux 安裝 Python 3.11 以上版本後，執行 `./tests/packaging/release.sh`，以臨時範例檔測試發行流程。若要核對實際檔案，請把同一次提交產生的[所有套件](packaging.zh-TW.md)放入 `dist/`，其中 DMG 與 ZIP 放在 `dist/macos/`。

```sh
./scripts/stage-release.sh "v$(python3 scripts/version.py)"
(cd dist/release && sha256sum --check --strict SHA256SUMS.txt)
```

腳本會建立新目錄，放入七個含版本號的下載檔和 SHA-256 校驗碼清單。若 `dist/release/` 已存在，請以第二個參數指定新的目錄，改在該處驗證。缺檔或檔案為空都會使腳本停止。

## 發布

**確定要公開發布後**，請在預定發行的提交上執行下列指令，推送與版本號一致的標籤。

```sh
tag="v$(python3 scripts/version.py)"
git tag "$tag"
git push origin "$tag"
```

[工作流程](../.github/workflows/build.yml)會在推送和 pull request 時建置並測試各平台套件。只有推送符合 Cargo 版本的標籤（例如 `v1.0.0`），且發行檔檢查與 GUI 測試都通過，才會觸發發布。發布作業會再次核對校驗碼，並建立附有自動產生之版本說明的 Release。只有這項作業有寫入權限，且不會覆蓋既有的 Release。
