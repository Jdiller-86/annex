# Reviewing household play

Use a native household build from an extracted desktop package. Run this in the repository with Python 3.10 or newer. Substitute the actual executable path on your platform. There is no server or web dependency.

```sh
python scripts/review_households.py artifacts/review --record target/release/annex.exe
```

The recorder uses the game's offscreen renderer, isolated saves and the real input handlers. It neither opens the game window nor sends operating system input. Expect roughly 2 GB of evidence. The command resumes completed sections if the executable and captures still match. Choose a fresh directory after a build change.

Open `artifacts/review/index.html` locally. Keep the directory intact if you move it. The executable hash and the hashes of each set of evidence identify this particular candidate. No result transfers to a different binary. The kit uses the browser's local storage for drafts when available. Export the JSON as you work. Nothing is sent elsewhere.

## Interaction references

The [PC manual for The Sims 3](https://eaassets-a.akamaihd.net/eahelp/manuals/the-sims-3-manual_PC.pdf) gives a useful precedent for selecting a resident by portrait and pausing to give orders. [Microsoft’s guidance on UI navigation](https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/112) informed the focus and back-navigation checks. In Annex, try switching residents with a portrait, following an activity into a submenu and backing out with Esc. Check that the selected resident and queued orders stay intact.

## What the machine checks

- Replay the same controls at 1130 × 755, 1920 × 1080 and 3840 × 2160. Check outcomes, label clipping, target sizes, overlap, context changes, isolated menus and continuity after save and load. Each named action has a budget of one or two inputs from a specified starting state. Those numbers describe individual steps. Time the complete tasks with players as described below.
- Search by intent, open help and follow a lesson to its tool. Switch to city management and back with F1. Check the same resident, camera and floor. Cancel a visit while loading, then re-enter. The first live frame must have all six bodies and all six portraits ready, with the household clock unchanged.
- Render 24 residents at home and in the editor across five ages, every palette skin tone, all haircuts, glasses and clothing types. Check the rig and the lighting around the eyes and cheeks. Check the same person in twelve expressions and measure convergence after a change. Look for holes around the lips, compare the face and clothes with and without the hover highlight, and check depth through a real window and over its wooden rail.
- Inspect normal room views, the side view and the following camera. Check both participants, the gift and ring case, supporting objects and the focus target. Check motion at 32 samples per second and recorded clips at 16 frames per second. Those are simulation samples and review footage, independent of the rendering benchmark.
- Compare the Face tab with the mirror after choosing another resident. The twelve shape cards keep their order and follow the selected skin tone. The wardrobe test checks for a unique visible image at each of the 144 positions. To regenerate the game’s own sample sheets after a design change, run `cargo test --release --locked paint_wardrobe -- --ignored` and inspect `artifacts/life/contours-review.png` and `artifacts/life/wardrobe-review.png` before updating both PNGs in `src/life/model/preview`.
- Run `python scripts/test_households.py` for negative controls. Missing captures, changed binaries, invalid ratings and incomplete or duplicate player records must fail closed.

## What people judge

An art reviewer inspects each age, viewing angle, outfit and action. In the portrait viewer left and right change the resident. Up and down change the angle. **Actual size** shows native pixels. In **Expressions**, identify all twelve faces before revealing any names. Choices can repeat. Choose **Unclear** when a pose is ambiguous. Lock the choices once. At least ten must match. The tool saves the first answers with the review. A low score calls for inspecting the confused poses and testing a new candidate. Watch every clip at speed, then step through contacts. Inspect the smallest and largest menu sizes at native resolution.

Log any serious defect as a blocker with the scene or frame. Examples include a prop detaching, a face made unreadable by lighting, a garment cutting through skin, a menu hiding an essential action, an unrecoverable edit or a lost save. Score anatomy, faces, motion, clothing, navigation and legibility individually. Each must earn at least 4 out of 5. A 4 allows minor imperfections. No blockers can remain.

A moderator runs eight tasks with at least five different first-time players on the same build. Use aliases. Keep the scorecard on a separate device.

1. Launch the reviewed **City & Households** executable with `--practice` for each player. For example, on Windows run `.\Annex.exe --practice` from the extracted folder. This opens a furnished home with four available adults, food, power, water, a free wall, sofa space and funds. Practice keeps its saves and settings in a fresh temporary folder.
2. Before each task press **F12** to reset the home, city, people and camera. For the cancellation task use **Shift+F12** instead. The selected resident will already be reading. A reset discards unsaved changes in this session. These keys only reset the game in practice mode.
3. Read only the goal. Start timing when the player gets control. Stop when selection changes, the correct order appears, the active order disappears, the edit takes effect in live play or city controls return. An order counts while paused. Travel and animation time do not count.
4. Record assistance, a wrong outcome or giving up as a miss. Keep late times. An alias and task results are all the scorecard needs. Close the game between players.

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

At least 90% of all attempts and at least 80% of attempts on each task must finish unaided within the limit. At five players that is 36 of 40 attempts overall and at least four on each task. These are the thresholds for independent sign-off. An alpha build can be distributed for testing while its assessment remains open. A small sample cannot guarantee that every player will find the game usable.

## A guided visit

1. Start **New household**. From the address list pick a person, check the doors and choose **Play this home**. Choose a portrait. Select somebody else and check which needs and activities belong to them.
2. Look at the kitchen. While paused, click **Hunger**. Check the activity strip, cancel the order, then click the fridge to choose a snack. Press **Space** to watch the resident walk there. Turn the camera towards the window, then press **Z** to check the face and the view outside.
3. Open **Edit people**. Change the resident’s complexion and compare the twelve faces. Keep the same hair, turn to a profile and adjust one feature. Undo and redo. Apply the change. Make sure the portrait and live character agree.
4. In **Buy**, search for a sofa. Rotate it into an aisle to see the placement warning. Put it where somebody can sit. Switch to **Build**, draw a wall, fit a door and apply the plan. Ask the resident to use the sofa.
5. Invite a neighbour over. Start a conversation and save mid-visit. Press **F1**, check the city’s electricity view, then come back to the same home. Load the save and check the visitor, household balance, furniture, camera and current activity.

Run this inspection after the timed trials. Keep these steps out of sight during an unaided test.

## Verify a decision

Export the review from **Assessment**. The command below recomputes the evidence hashes, matches the executable, and validates the scores, blockers and timed results. Supplying `--require-review` without a real review fails. A successful recording alone leaves human assessment open.

```sh
python scripts/review_households.py artifacts/review --game target/release/annex.exe --require-review --review answers.json
```
