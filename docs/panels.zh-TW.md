# 側欄與工作表

[acalc](../README.zh-TW.md) · [English](panels.md)

從 **View** 開啟側欄，一次顯示一個面板。選 **View → Basic** 或按 `Ctrl+F4` 即可關閉側欄。

## 歷程記錄（History）· Ctrl+H

點選結果即可將它帶回顯示區。標準、科學和統計模式共用本次開啟程式後的記錄，程式設計師模式的運算不會列入。按 `Ctrl+Shift+D` 可清空清單。離開程式後記錄會消失。

![標準模式與三筆歷程記錄，畫面顯示 0.1 + 0.2 = 0.3](images/history.png)

## 單位換算（Unit conversion）· Ctrl+U

選擇類別，設定 **From**（原單位）和 **To**（目標單位），在側欄的 **Value** 欄輸入數值。例如依序選 **Length → Meters → Inches**，輸入 `1.27` 公尺即可得到 `50` 英吋。

![單位換算側欄將 1.27 公尺換算成 50 英吋](images/conversion.png)

其他類別包含角度、面積、能量、功率、壓力、溫度、時間、速度、體積與重量／質量。

## 日期計算（Date calculation）· Ctrl+E

填入 **From** 與 **To** 即可查看日期差，支援 1601 至 9999 年。若要從 **From** 日期往前或往後推算，在 **Years**、**Months** 和 **Days** 輸入正負數。例如從 2024-03-01 起算，將 **Days** 設為 `-1`，其他兩欄維持 `0`，結果是 2024-02-29。

## 工作表（Worksheets）

在 **View → Worksheets** 選擇 **Mortgage**（房貸）、**Vehicle lease**（車輛租賃）或兩種 **Fuel economy**（油耗）工作表之一。先在 **Solve for** 選擇要求的欄位，填寫其他數值後按 **Calculate**。房貸期限用年，車輛租期用月。

例如選 **Fuel economy (L/100 km)**，指定求 **Economy**。輸入里程 `500` 公里與用油量 `35` 公升，得到每百公里 `7` 公升。**mpg** 工作表則使用英里與加侖。
