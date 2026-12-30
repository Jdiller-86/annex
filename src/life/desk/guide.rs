//! Optional, task-based help. The links open the same tools used in live
//! play. Looking up a task does not order it or change the player's home.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Guide {
    topic: usize,
    from_menu: bool,
}
impl Guide {
    pub(super) fn new(from_menu: bool) -> Self {
        Self {
            topic: 0,
            from_menu,
        }
    }
}
#[derive(Clone, Copy)]
enum Link {
    Tray(Pane),
    Food,
    Appearance,
    Furniture,
    Structure,
    City,
}
struct Lesson {
    name: &'static str,
    icon: Icon,
    key: &'static str,
    steps: [(&'static str, &'static str); 3],
    button: &'static str,
    go: Link,
}
const TOPICS: &[Lesson] = &[
    Lesson {
        name: "First evening",
        icon: Icon::Play,
        key: "Space to pause or play",
        steps: [
            (
                "Choose who to play",
                "Choose a portrait at the bottom left. The bars beside it show how that person is feeling.",
            ),
            (
                "Give one direction",
                "Click a person, a piece of furniture or a need. Choose an action. Their activity appears at the top left.",
            ),
            (
                "Let time pass",
                "Press Space. Use 1, 2 or 3 to change speed. In Activities, check My day for ideas before choosing what happens next.",
            ),
        ],
        button: "Open activities",
        go: Link::Tray(Pane::Actions),
    },
    Lesson {
        name: "Camera and floors",
        icon: Icon::Zoom,
        key: "Z for a close-up",
        steps: [
            (
                "Find someone",
                "Double-click their portrait to follow them across rooms and floors. Press Z for a closer view, then Z again to zoom out.",
            ),
            (
                "Look around",
                "Scroll to zoom. Hold the right mouse button and drag to turn and tilt. Press Home to fit the whole home on screen.",
            ),
            (
                "See through a wall",
                "Press V to change the cutaway. Use Page Up and Page Down to switch floors. Press X to see the outside, then X to come back.",
            ),
        ],
        button: "Show camera keys",
        go: Link::Tray(Pane::Home),
    },
    Lesson {
        name: "Meals and needs",
        icon: Icon::Meal,
        key: "Click a need or use Find",
        steps: [
            (
                "See who needs help",
                "A short bar means a need is low. Click Hunger for something to eat. The other six bars work the same way.",
            ),
            (
                "Choose a meal",
                "Click the fridge for a snack or the cooker to prepare food. Use Find to see food choices and what they require.",
            ),
            (
                "If the kitchen won’t work",
                "Check groceries, water and electricity under Home. Clear space in front of appliances. Try ordering dinner while you fix the problem.",
            ),
        ],
        button: "Find food",
        go: Link::Food,
    },
    Lesson {
        name: "Change a plan",
        icon: Icon::Undo,
        key: "P for activities",
        steps: [
            (
                "See what’s next",
                "Read the action strip at the top left. The first action is happening now. New choices go to the end.",
            ),
            (
                "Cancel or reorder",
                "Click the × on an action to cancel it. To bring a later action forward, use Do next. The current activity can finish first.",
            ),
            (
                "Decide who’s in control",
                "Choose Autonomy beside the need bars. My directions lets you plan the day. Independent lets a resident make their own choices.",
            ),
        ],
        button: "Open my day",
        go: Link::Tray(Pane::Actions),
    },
    Lesson {
        name: "Talk to someone",
        icon: Icon::Chat,
        key: "People beside Activities",
        steps: [
            (
                "Pick a person to play",
                "Choose your own portrait at the bottom left. Then click someone else in the room or select them under People.",
            ),
            (
                "Start small",
                "Try Catch up, a joke or a shared interest. Watch their reaction. A tired friend might prefer a quiet chat to an outing.",
            ),
            (
                "Keep in touch",
                "Open People to call a contact or invite them over. Check the journal to see what people remember about your time together.",
            ),
        ],
        button: "Open people",
        go: Link::Tray(Pane::Connections),
    },
    Lesson {
        name: "Jobs and spending",
        icon: Icon::Work,
        key: "Budget beside the address",
        steps: [
            (
                "Find a job",
                "Choose a working-age resident and open Work. Compare the schedule, pay and travel time. School-age residents have their own school routine.",
            ),
            (
                "Prepare for the day",
                "Allow time for breakfast and travel. Work shows how a shift went and which skills help with advancement.",
            ),
            (
                "Plan your spending",
                "Open Budget for bills and cash. Check the balance before buying furniture. The household pays for renovations from its own funds.",
            ),
        ],
        button: "Open work",
        go: Link::Tray(Pane::Work),
    },
    Lesson {
        name: "Change a look",
        icon: Icon::Person,
        key: "C to edit people",
        steps: [
            (
                "Choose a resident",
                "Open Edit people. Use the portraits on the left to choose someone. Drag the preview to turn them.",
            ),
            (
                "Try a new look",
                "Choose Hair for a new cut or colour. Select Clothes to change the outfit. Click a feature in the portrait to edit it directly.",
            ),
            (
                "Keep your changes",
                "Undo steps back through your edits. Choose Apply household to keep the changes or Cancel to leave the original alone.",
            ),
        ],
        button: "Edit residents",
        go: Link::Appearance,
    },
    Lesson {
        name: "Furnish a room",
        icon: Icon::Shop,
        key: "F to buy",
        steps: [
            (
                "Find an item",
                "Open Buy. Browse by room or use, or search by name. Choose a sofa and a fabric colour. Customize changes individual materials.",
            ),
            (
                "Place it",
                "Move the preview into the room. Press R to rotate. Leave space on the shaded tiles so someone can sit down.",
            ),
            (
                "Check the cost",
                "Use Undo to take back a purchase. Store keeps an item for later. Choose Apply & play to pay for the changes and use the room.",
            ),
        ],
        button: "Browse sofas",
        go: Link::Furniture,
    },
    Lesson {
        name: "Build a doorway",
        icon: Icon::Build,
        key: "B to build",
        steps: [
            (
                "Choose a wall",
                "In Build, open Rooms. Use an existing interior wall, or choose Wall and drag across a room to divide it.",
            ),
            (
                "Fit a door",
                "Choose Door and click a plain section of wall. Move furniture out of the way on both sides. Keep a route to the front door.",
            ),
            (
                "Test the room",
                "Check the warnings and choose Apply & play. Click the floor on the other side and choose Go here to try it out.",
            ),
        ],
        button: "Open room tools",
        go: Link::Structure,
    },
    Lesson {
        name: "Return to the city",
        icon: Icon::City,
        key: "F1 to switch modes",
        steps: [
            (
                "Finish your edits",
                "Apply or discard an open draft. Press Esc to back out of a panel. Choose Menu, then Manage city, or press F1.",
            ),
            (
                "Keep an eye on time",
                "The city opens paused. Residents keep living when you start the clock. Planning at city speed can pass several days quickly.",
            ),
            (
                "Come back home",
                "With no building selected, press F1 again to return to this household. To visit another, select an occupied home first.",
            ),
        ],
        button: "Go to city management",
        go: Link::City,
    },
];

impl Life {
    pub(crate) fn back_from_guide(&mut self) -> bool {
        self.desk.guide.take().is_some_and(|g| g.from_menu)
    }
}
impl Game {
    pub(super) fn home_guide(&mut self, ui: &Ui, screen: Rect) {
        let guide = self.life.desk.guide.as_mut().unwrap();
        let p = ui.painter();
        let r = Rect::from_center_size(screen.center(), v(802., 515.));
        card(p, r);
        heading(p, r, "How to play");
        txt(p, r.left() + 151., r.top() + 21., "Household", 15., SOFT);
        if labeled(
            ui,
            inset(r, 680., 9., 110., 35.),
            Icon::Left,
            if guide.from_menu { "Back" } else { "Resume" },
            false,
        )
        .clicked()
        {
            self.menu_back();
            return;
        }
        for (i, lesson) in TOPICS.iter().enumerate() {
            let side = inset(r, 14., 56. + i as f32 * 45., 210., 39.);
            if labeled(ui, side, lesson.icon, lesson.name, guide.topic == i).clicked() {
                guide.topic = i;
            }
        }
        let lesson = &TOPICS[guide.topic];
        let body = inset(r, 238., 56., 549., 444.);
        well(p, body);
        txt(
            p,
            body.left() + 22.,
            body.top() + 32.,
            lesson.name,
            22.,
            PAPER,
        );
        txt(
            p,
            body.left() + 22.,
            body.top() + 61.,
            lesson.key,
            15.,
            FOAM,
        );
        divider(p, inset(body, 22., 82., 505., 1.));
        for (i, (verb, description)) in lesson.steps.iter().copied().enumerate() {
            let y = body.top() + 105. + i as f32 * 92.;
            let point = pt(body.left() + 35., y);
            p.circle_filled(point, 13., PLATE);
            mid(
                p,
                Rect::from_center_size(point, v(26., 26.)),
                i + 1,
                15.,
                GOLD,
            );
            let x = point.x + 29.;
            txt(p, x, y, verb, 17., PAPER);
            wrap(p, rect(x, y + 16., 460., 59.), description, 15., SOFT);
        }
        let target = inset(body, 277., 380., 250., 43.);
        if self.life.world.as_ref().and_then(World::asking).is_some()
            && !matches!(lesson.go, Link::City)
        {
            disabled(
                ui,
                target,
                "Decision pending",
                "Resume and make your household decision first",
            );
        } else if action(ui, target, lesson.button, GOLD) {
            self.life.desk.guide = None;
            self.menu_back();
            self.open_lesson(lesson.go);
        }
    }

    fn open_lesson(&mut self, link: Link) {
        self.with_control(|d, _| {
            d.switch(Pane::None);
            match link {
                Link::Tray(pane) => {
                    d.switch(pane);
                    if pane == Pane::Home {
                        d.tab = 3
                    }
                }
                Link::Food => {
                    d.switch(Pane::Find);
                    d.find = find::Search::food();
                }
                Link::Furniture => {
                    d.project.find_products("sofa".into());
                    d.send(Command::Switch(Pane::Shop));
                }
                Link::Structure => {
                    d.project.structure();
                    d.send(Command::Switch(Pane::Build));
                }
                Link::Appearance => d.send(Command::People),
                Link::City => d.send(Command::City),
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hud::Menu, life::tests::town};

    #[test]
    fn guide_links_open_live_controls_without_spending_money_or_issuing_orders() {
        let mut g = town();
        let world = serde_json::to_value(&g.life.world).unwrap();
        for lesson in TOPICS {
            if matches!(lesson.go, Link::City) {
                continue;
            }
            g.open_lesson(lesson.go);
            let d = &g.life.desk;
            match lesson.go {
                Link::Tray(p) => assert_eq!(d.pane, p),
                Link::Food => assert_eq!(d.pane, Pane::Find),
                Link::Appearance => assert!(d.studio.is_some()),
                Link::Furniture => assert_eq!(d.pane, Pane::Shop),
                Link::Structure => assert_eq!(d.pane, Pane::Build),
                Link::City => unreachable!(),
            }
            if d.pane.editing() || d.studio.is_some() {
                g.with_control(|d, g| d.run(g, Command::Discard).unwrap());
            }
            assert_eq!(serde_json::to_value(&g.life.world).unwrap(), world);
        }
        g.open_lesson(Link::City);
        assert!(!g.life.playing() && g.life.desk.pane == Pane::None);
        g.key(KeyCode::F1);
        assert!(g.life.playing());
        assert_eq!(serde_json::to_value(&g.life.world).unwrap(), world);
    }
    #[test]
    fn help_returns_to_the_place_it_opened() {
        let mut g = town();
        g.set_speed(1);
        g.key(KeyCode::Slash);
        assert_eq!(g.slots.menu, Some(Menu::Pause));
        assert!(g.life.desk.guide.is_some());
        g.key(KeyCode::Escape);
        assert!(g.slots.menu.is_none() && g.life.desk.guide.is_none());
        assert_eq!(g.speed, 1);
        g.open_menu();
        g.life.desk.guide = Some(Guide::new(true));
        g.key(KeyCode::Escape);
        assert_eq!(g.slots.menu, Some(Menu::Pause));
        assert!(g.life.desk.guide.is_none());
        g.key(KeyCode::Escape);
        g.key(KeyCode::KeyF);
        g.key(KeyCode::Slash);
        assert!(g.slots.menu.is_none() && g.life.desk.guide.is_none());
        assert!(g.life.build.is_some());
    }
}
