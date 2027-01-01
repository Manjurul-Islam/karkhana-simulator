# Lab 1: Fault or power cut?

[বাংলা](1-fault-or-power-cut.bn.md) · [All labs](README.md)

Steam pressure is falling. Is the boiler broken, or has the whole factory lost power? You will cause both and find out which readings tell them apart.

**You need:** a browser. Open the [demo](https://manjurul-islam.github.io/karkhana-simulator/), or your own copy of the app.

## 1. Look at a healthy plant

1. Press **Reset** and confirm. Then press **Pause**.
2. Copy this table and fill in the first column.

| | Normal | Boiler fault | Power cut |
| --- | --- | --- | --- |
| Machines Running | | | |
| Active Alarms | | | |
| Steam Boiler: Steam pressure | | | |
| Steam Boiler: alarm text | | | |
| Dye Vessel: alarm text | | | |
| Power Distribution: Line voltage | | | |

## 2. Break the boiler

1. On the Steam Boiler card, press **Inject Fault**.
2. Press **Resume**. Wait until about 30 seconds of Simulation Time have passed, then press **Pause**. A few seconds more or less is fine.
3. Fill in the second column.

## 3. Cut the power

1. Press **Reset** and confirm, then **Pause**.
2. Press **Simulate Outage**.
3. Press **Resume**, wait about 30 seconds again, then press **Pause**.
4. Fill in the third column.

<details>
<summary>Check your table</summary>

| | Normal | Boiler fault | Power cut |
| --- | --- | --- | --- |
| Machines Running | 6 / 6 | 5 / 6 | 0 / 6 |
| Active Alarms | 0 | 2 | 6 |
| Steam Boiler: Steam pressure | about 8 bar | about 3.4 bar | about 3.4 bar |
| Steam Boiler: alarm text | none | Burner lockout | Site outage |
| Dye Vessel: alarm text | none | Low steam pressure | Site outage |
| Power Distribution: Line voltage | about 400 V | about 400 V | 0 V |

If the Dye Vessel has no alarm after the boiler fault, run a few seconds longer. It appears when steam drops below 4 bar, about 25 seconds after the fault.

</details>

## 4. Think about it

**Question 1.** Which row is the same for both problems? What does that mean for a dashboard that shows only that row?

<details>
<summary>Answer</summary>

Steam pressure. It falls at the same speed either way, because the burner has stopped in both cases. A dashboard that shows only steam pressure can say that something is wrong, but not what.

</details>

**Question 2.** After the boiler fault there were two alarms. Which machine should an engineer visit first?

<details>
<summary>Answer</summary>

The boiler. The dye vessel is healthy and still running. Its alarm is a result of the boiler stopping. The time helps you see this: Burner lockout came first, and Low steam pressure came about 25 seconds later.

</details>

**Question 3.** Write one rule that tells the two problems apart.

<details>
<summary>Answer</summary>

One good rule: if the line voltage is 0 and every machine stopped at once, it is a power cut. If the voltage is normal and only one machine has a fault, start with that machine.

</details>

## 5. Bring the power back

1. The plant is still without power. Press **Restore Power**, then **Resume**.
2. Watch the Dye Vessel card for 20 seconds.

**Question 4.** All six machines start at once, but the Dye Vessel shows a new alarm. Why, and when does it go away?

<details>
<summary>Answer</summary>

The alarm is Low instrument air. The air tank emptied during the cut, and the compressor needs time to fill it. The alarm clears after about 15 seconds, when Receiver pressure on the Air Compressor card passes 4.5 bar. The power is back, but the plant is not ready yet.

</details>

## Challenge

Inject a boiler fault, cut the power, then restore it. Before you press the last button, write down what you expect the boiler to do.

<details>
<summary>Answer</summary>

The boiler stays stopped with Burner lockout. During the cut its alarm said Site outage, which hid the fault. Returning power does not repair a broken machine.

</details>

Press **Save File** if you want to keep your work or hand it in. Next: [Lab 2](2-one-reading-two-routes.md).
