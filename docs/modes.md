# Calculator modes

[acalc](../README.md) · [繁體中文](modes.zh-TW.md)

Choose a mode under **View** or use the [keyboard shortcuts](shortcuts.md). Switching modes clears the current calculation. To reuse a previous result, open [History](panels.md).

## Standard · Alt+1

Operations run from left to right. Type `2 + 3 * 4 =` and the calculator adds first, then multiplies `5` by `4` to give `20`. Press `=` again to repeat the last operation and get `80`.

## Scientific · Alt+2

The same input gives `14`. Parentheses take priority, followed by powers and roots, then multiplication, division and remainder, then addition and subtraction. Type `(2 + 3) * 4 =` to get `20`.

![Scientific keypad with Degrees selected and 2 + 3 × 4 evaluated as 14](images/scientific.png)

Select **Degrees**, **Radians** or **Grads** before using trigonometric functions. **Inv** and **Hyp** stay on until you press them again.

## Programmer · Alt+3

Choose **Word** (16 bits), select **Hex** and enter `BEEF`. Switch to **Dec** to see `-16657`. Decimal shows the signed two’s complement value. Hex, octal and binary show the bit pattern.

![Hexadecimal BEEF with the low 16 bits active and the remaining bits dimmed](images/programmer.png)

Click a bit to flip it. Press Space to flip the selected bit again. Logic operations, shifts and rotations stay within the selected width (8, 16, 32 or 64 bits). **Rsh** shifts in zeros.

## Statistics · Alt+4

1. Enter `10` and click **Add**.
2. Press **CE** to clear the entry. Enter `20` and click **Add**. Repeat for `30`.
3. Click **avg** to get `20`. Use **CAD** to clear the data set.

![Statistics showing the values 10, 20 and 30 with their mean of 20](images/statistics.png)

The other keys give the count, square of the mean, sum, sum of squares, population standard deviation and sample standard deviation.
