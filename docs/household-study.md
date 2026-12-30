# Household play · Original design study

**Written for 0.7.** This page records the proposal and some ideas that remain open. For the playable feature and its limits see [Households](households.md). In 0.7 the game ends at the doorstep. Annex already fits buildings to streets, tracks occupancy and renders rooms through windows. This proposal would let a player enter any occupied home and keep playing the same city from the family's point of view.

## An evening on Cherry Street

Select the lit upstairs room above a porch. The address card says that Ana works evenings at the clinic, her dad Mirek has taken up gardening and her son Leo is due on stage at the school concert. A small plan identifies their flat when the building has several homes. Choose **Spend time here**. Time pauses. The camera follows the front walk, the roof lifts off, and Mirek and Leo are halfway through dinner. Ana is finishing a shift three blocks away. Everyone who lives here is playable. Looking in on the neighbours never makes you responsible for their lives.

Ana promised to hear Leo play. Her relief at the clinic is late because a bridge has closed. The bus Leo would normally take with Ana stops running before the concert ends. Switch to Ana and ask a co-worker to cover the last half hour, pay a neighbour to drive Leo, or ask Mirek to go with him. Each option depends on something the family has done. A colleague who took last weekend's shift wants a favour back. The neighbours have fallen out over a dog. Mirek has left his hearing aids in a wet coat by the back door. The player can find them, make peace next door, improvise a new arrangement or let the concert go ahead without Ana.

There should be a good evening to play even if the bridge runs perfectly. Leo can invite a friend over to practise. Someone has to clear the table to make space. A timid first performance can become a regular kitchen concert, and a relationship can change without a money reward. The game remembers who showed up.

Later the player can return to city hall, inspect the affected trips and fund later buses. Riders across the district benefit. Ana's missed promise still matters. No one has to redesign a city to get through dinner.

## What makes a household worth returning to

- **People have intentions.** Choose one person, queue an action on a place, person or object, and see the time, cost and reason for any hesitation. Other family members follow their own priorities. Give them broad preferences, cancel an action or let them act. A short explanation such as “Finishing the meal before work” makes autonomy understandable.
- **Relationships have two sides.** Affection, trust and obligation can differ in each direction. A shared history influences invitations, help, arguments and reconciliation. A small set of important memories with people, place and consequence outlasts passing moods. Children, partners, housemates and older relatives have different choices and responsibilities.
- **Homes make a difference.** A quiet sleeping space helps a night worker. A second key lets a neighbour collect a child. A broken tap changes the morning routine. Objects have owners, places, condition and usable space. People can carry, share, interrupt, put down and resume activities. Social play needs group activities and conversations during other tasks.
- **Life has a horizon.** Pay and rent, friendships, school, careers, skills, celebrations, caring, growing older and moving house should form connected stories. The family keeps its possessions, memories and ties after moving. Success is defined by the player. City growth is never contingent on tending to a hunger bar.

## Moving between scales

A day needs enough time for a conversation, a journey and a change of plan. The current mayor clock advances a month in one real minute. Running a family's evening against that clock would leave no time for decisions.

Use one calendar and two rates. In a household, prototype one game minute per real second at normal speed. Set the sun, work shifts, transport and opening hours from local time. Advance the monthly ledger once at the same boundary whichever view crosses it. Pause before switching, keep queued actions, and resume only when the player chooses. Going up to check a route during dinner retains the household rate. A separate, explicit **Resume city speed** action previews how much time will pass and which commitments need attention. Bookmarks return to a person, even after a move.

For a favourite household, let the player choose how to handle major events while away. They can ask to pause for a decision or delegate it. Never surprise them with months of ageing from moving the camera. On return, present a brief account of changes, with the next playable decision first.

A residence draws its occupants from the existing building total. When a household becomes persistent, reserve that share of population, jobs and housing. Return its contribution to the district exactly once. A family paying rent transfers money to its landlord. Only tax receipts belong in the municipal ledger. Everyday local choices should affect city numbers in proportion to their real size. A power cut can spoil a meal and a shop's stock. Replacing one fridge cannot fix a citywide deficit.

## What to keep from the city builder

1. Give an address, dwelling, person and persistent object separate identities. A façade can change without replacing its tenants. Eviction, death and demolition need explicit outcomes. Relocating a family must release the old address. A lost or re-ordered parcel index cannot stand in for a person's identity.
2. Use the [same internal plans](designs.md) for the distant silhouette, the view through the windows and the floor people walk on. The current room markings are a starting point. Add floor heights, wall thickness, connected stairs, door swing and threshold space, furniture reach, clear routes and storage. Validate that someone can get from the street to a usable bed, bathroom and cooking surface. Test both mirrored and hillside variants.
3. Keep citywide demand, congestion, jobs and services statistical. Give the current household and nearby participants full interactions, object reservations, animation and local navigation. Resolve distant commitments as scheduled events. Keep identity, decisions and outcomes durable. Moving the camera must never reroll the family or alter the result of a shift.
4. Keep existing city saves readable. Prove an older city loads, enters a residence, saves during an interrupted activity and resumes exactly once. Design the persistence change and obtain approval before introducing a breaking schema change. No new household records are written by 0.7.

## What the player sees during a zoom

The building, its shadows, the street and the front door remain registered throughout. Stream by projected screen coverage, direction of travel and likely selection. Approach the front door and the engine prepares that address, including visible rooms and their neighbours. Merely crossing a neighbourhood should never create thousands of furniture simulations.

Use a common physical material description. At map scale keep the roof profile, ridge, major shadows and large colour variation. At house scale resolve tile courses, individual window reveals, glazing and wood grain. At arm's length resolve tool marks, fabric weave, worn edges, handles and contact shadows. Author surface size in metres. Generate filtered colour, normal and roughness levels together so brick spacing, shine and colour survive a change in scale. Share repeated surfaces. Spend unique texture memory on touched objects, family possessions and deliberate wear. Avoid baking a light or a closed curtain into an asset that can change while it is in view.

Load the approaching rooms on workers. Hand off only once the replacement can draw, share transforms and lighting through the transition, and keep the previous level available during a reversal. Cut away obstructing ceilings and walls only in household view. Give stairs, split levels and small bathrooms deliberate camera behaviour. On a cold jump across town keep the address and controls responsive while the new scene resolves. Defer incidental detail first. Never let a person, required object or route disappear.

## What would earn a full milestone

First prove a week in a house on a hill and a flat above a shop. Try them with a child, a single adult and unrelated housemates. Play a quiet day, a social visit, a failed commute and a power outage. Switch homes mid-action, change a city service, abandon the district for a month and return. Compare that timeline with one that never opened the camera. Ask players to explain what happened, why a character acted, and what they want to do tomorrow.

Measure cold and warm traversals from a populated 6,000-lot city, including a fast reversal and an instant jump to another home. Capture frame-time distributions, the slowest frames, GPU memory high-water mark, upload time, input delay and any visible material or geometry handoff. Compare 1440p against the existing 6.06 ms frame goal and inspect native 4K captures separately. Screen-record normal play and look for texture swimming, faces appearing late, light leaking through ceilings and camera collisions. Test repeated visits for unbounded memory growth.

The first week is a production test. A full release needs sustained family progression, a useful variety of homes and objects, expressive animation, accessible controls, dependable saving and reasons to return across generations. Decide the production scale from measured costs and playtests before promising a release date or a frame rate indoors.
