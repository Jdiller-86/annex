# Reviewing household play

Use a native household build from an extracted desktop package. Run this in the repository with Python 3.10 or newer. Substitute the actual executable path on your platform. There is no server or web dependency.

```sh
python scripts/review_households.py artifacts/review --record target/release/annex.exe
```

The recorder uses the game's offscreen renderer, isolated saves and the real input handlers. It neither opens the game window nor sends operating system input. Expect roughly 2 GB of evidence. The command resumes completed sections if the executable and captures still match. Choose a fresh directory after a build change.

Open `artifacts/review/index.html` locally. Keep the directory intact if you move it. The executable hash and the hashes of each set of evidence identify this particular candidate. No result transfers to a different binary. The kit uses the browser's local storage for drafts when available. Export the JSON as you work. Nothing is sent elsewhere.

## What the machine checks

- Replay the same controls at 1130 × 755, 1920 × 1080 and 3840 × 2160. Check outcomes, label clipping, target sizes, overlap, context changes, isolated menus and continuity after save and load. Each named action has a budget of one or two inputs from a specified starting state. Those numbers describe individual steps, not the full time to complete a task.
- Render 24 residents at home and in the editor across five ages, every palette skin tone, all haircuts, glasses and clothing types. Check the rig and the lighting around the eyes and cheeks. Check the same person in twelve expressions and measure convergence after a change.
- Inspect normal room views, the side view and the following camera. Check the head, supporting objects and focus target, motion at 32 samples per second, and recorded clips at 16 frames per second. Those are simulation samples and review footage, independent of the rendering benchmark.
- Run `python scripts/test_households.py` for negative controls. Missing captures, changed binaries, invalid ratings and incomplete or duplicate player records must fail closed.

## What people judge

An art reviewer inspects each age, viewing angle, outfit and action. In the portrait viewer left and right change the resident. Up and down change the angle. **Actual size** shows native pixels. Name each expression before revealing the labels. Watch every clip at speed, then step through contacts. Inspect the smallest and largest menu sizes at native resolution.

Log any serious defect as a blocker with the scene or frame. Examples include a prop detaching, a face made unreadable by lighting, a garment cutting through skin, a menu hiding an essential action, an unrecoverable edit or a lost save. Score anatomy, faces, motion, clothing, navigation and legibility individually. Each must earn at least 4 out of 5. A 4 allows minor imperfections. No blockers can remain.

A moderator runs eight tasks with at least five different first-time players on the same build. Use aliases. Keep the scorecard on a separate device. Begin each task in live play in a private copy of the same household with food, power, water, two available adults, a free wall, room for a sofa and funds. Prepare an active order for the cancellation task. Reset between tasks. Read only the goal, start timing when the player gets control and stop when the game confirms the result. Record assistance or giving up as a miss. Keep late times.

| Goal | Limit in seconds |
|---|---:|
| Switch resident | 15 |
| Get food | 20 |
| Start a conversation | 30 |
| Cancel an action | 15 |
| Edit and keep a hairstyle | 60 |
| Buy and place a sofa | 60 |
| Add an interior door | 90 |
| Return to city management | 30 |

At least 90% of all attempts and at least 80% of attempts on each task must finish unaided within the limit. At five players that is 36 of 40 attempts overall and at least four on each task. The threshold is a release decision for this sample. A small sample cannot guarantee that every player will find the game usable.

## Verify a decision

Export the review from **Assessment**. The command below recomputes the evidence hashes, matches the executable, and validates the scores, blockers and timed results. Supplying `--require-review` without a real review fails. A successful recording alone leaves human assessment open.

```sh
python scripts/review_households.py artifacts/review --game target/release/annex.exe --require-review --review answers.json
```
