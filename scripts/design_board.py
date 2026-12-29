"""Drawing surface for design.py. Tk and the workshop are development-only."""
from concurrent.futures import ThreadPoolExecutor
from copy import deepcopy
import tempfile
from pathlib import Path
import tkinter as tk
from tkinter import ttk, messagebox, simpledialog

import design

ROOMS = {
    "E": ("Entry", "#f8bc68"), "G": ("Back door", "#f6a177"),
    "H": ("Hall", "#d6dedf"), "S": ("Stair", "#c0b7e3"),
    "L": ("Living", "#9edabe"), "K": ("Kitchen", "#b6d189"),
    "D": ("Dining", "#d2dc9d"), "B": ("Bedroom", "#9cc9ee"),
    "W": ("Bath", "#8bc3ca"), "J": ("Study", "#b7c5de"),
    "A": ("Balcony", "#81cd9e"), "R": ("Shop", "#d7aa89"),
    "O": ("Office", "#9fc3cf"), "U": ("Service", "#afadad"),
    "Q": ("Meeting", "#dab2c3"),
}
OPTIONS = {
    "use": "apartments shop office",
    "attic": "flue lights lantern dormers",
    "flue": "kitchen lounge",
    "canopy": "hip gable point flat",
    "door": "local panelled craftsman fanlight plank modern",
    "patio": "local sliding french folding",
    "modern": "gable front hip flat shed",
}
PAPER = "#f7f6f1"
INK = "#1e3140"
ACCENT = "#166554"
DIM = "#53626c"


def choices(page):
    block = "use" in page["build"]
    return {
        **OPTIONS,
        "form": "court row terrace loft" if block else
            "cape ranch front_gable cross_gable pavilion corner_bay gambrel bungalow",
        "roof": "gable hip mansard flat" if block else
            "gable front hip gambrel saltbox dutch jerkinhead",
    }


def label(where, text, **options):
    return tk.Label(where, text=text, fg=INK, bg=PAPER, **options)


def menu(where, variable, values, width, command=None):
    box = ttk.Combobox(where, values=values, textvariable=variable, state="readonly", width=width)
    if command:
        box.bind("<<ComboboxSelected>>", lambda event: command())
    return box


class Board:
    def __init__(self, root, library, study):
        self.root = root
        self.source = library
        self.names = [p["name"] for book in self.source.values() for p in book]
        self.worker = ThreadPoolExecutor(max_workers=1)
        self.future = None
        self.temp = tempfile.TemporaryDirectory(prefix="annex-workshop-")
        self.brush = tk.StringVar(value="L")
        self.selected = tk.StringVar(value=study["name"])
        self.status = tk.StringVar()
        root.title("Annex    /    Plan workshop")
        root.configure(bg=PAPER)
        root.minsize(1000, 652)
        root.geometry(f"{min(root.winfo_screenwidth()-40, 1360)}x{min(root.winfo_screenheight()-86, 806)}")
        root.protocol("WM_DELETE_WINDOW", self.close)
        root.bind("<Control-s>", lambda e: self.run("save"))
        root.bind("<Control-z>", lambda e: self.undo())
        root.bind("<Control-Return>", lambda e: self.run("preview"))

        bar = tk.Frame(root, bg=INK, padx=14, pady=10)
        bar.pack(fill="x")
        tk.Label(bar, text="ANNEX    /    PLANS", font=("Segoe UI", 11, "bold"),
                 bg=INK, fg="white").pack(side="left", padx=(0, 15))
        self.picker = menu(bar, self.selected, self.names, 24, self.pick)
        self.picker.pack(side="left")
        for title, callback in [
            ("Save page", lambda: self.run("save")),
            ("Validate", lambda: self.run("check")),
            ("Duplicate", self.duplicate),
            ("Undo", self.undo),
            ("Reset", self.reset),
        ]:
            ttk.Button(bar, text=title, width=10, command=callback).pack(side="right", padx=2)

        self.message = label(root, "", textvariable=self.status, anchor="w", padx=15, pady=8)
        self.message.pack(side="bottom", fill="x")
        left = tk.Frame(root, bg=PAPER, padx=14)
        left.pack(side="left", fill="y")
        floors = tk.Frame(left, bg=PAPER)
        floors.pack(fill="x")
        self.grids = {}
        for i, level in enumerate(["ground", "upper"]):
            label(floors, level.title() + " floor   ·   street ↑", font=("Segoe UI", 10, "bold")
                  ).grid(row=0, column=i, pady=6)
            canvas = tk.Canvas(floors, width=208, height=182, bg="#e5e7e2", highlightthickness=0)
            canvas.grid(row=1, column=i, padx=4)
            canvas.bind("<Button-1>", lambda event, l=level: self.apply(event.x, event.y, l))
            self.grids[level] = canvas

        label(left, "Rooms", font=("Segoe UI", 10, "bold")).pack(anchor="w", pady=(8, 2))
        tray = tk.Frame(left, bg=PAPER)
        tray.pack(fill="x")
        for i, (code, (name, color)) in enumerate(ROOMS.items()):
            tk.Radiobutton(tray, text=name, value=code, variable=self.brush, indicatoron=False,
                           selectcolor=INK, fg=INK, bg=color, activebackground=color,
                           font=("Segoe UI", 9), borderwidth=0, height=1, width=10,
                           command=self.select_room).grid(row=i//5, column=i%5, sticky="ew", padx=1, pady=1)
        for i in range(5):
            tray.columnconfigure(i, weight=1)
        self.tray = tray
        self.select_room()
        label(left, "Structure", font=("Segoe UI", 10, "bold")).pack(anchor="w", pady=(8, 1))
        self.settings = tk.Frame(left, bg=PAPER)
        self.settings.pack(fill="x")

        right = tk.Frame(root, bg=PAPER, padx=10)
        right.pack(side="left", expand=True, fill="both")
        controls = tk.Frame(right, bg=PAPER, pady=8)
        controls.pack(fill="x")
        self.inputs = {}
        for name, values, value, width in [
            ("site", design.SITES, study["site"], 11),
            ("style", design.STYLES, study["style"], 14),
            ("variant", list(range(16)), study["variant"], 4),
            ("view", design.VIEWS, study["views"][0], 9),
        ]:
            variable = tk.StringVar(value=str(value))
            self.inputs[name] = variable
            slot = tk.Frame(controls, bg=PAPER)
            slot.pack(side="left", padx=(0, 7))
            label(slot, name.title(), anchor="w").pack(fill="x")
            menu(slot, variable, values, width, self.stale).pack()
        self.preview_button = tk.Button(controls, text=" Render ", command=lambda: self.run("preview"),
                                        bg=ACCENT, fg="white", relief="flat", padx=12, pady=6)
        self.preview_button.pack(side="right", anchor="s")
        self.image = tk.Canvas(right, highlightthickness=0, bg="#162834")
        self.image.pack(expand=True, fill="both")
        self.image.bind("<Configure>", self.center)
        self.legend = label(right, "Ctrl+Enter renders this draft in the game. Ctrl+S saves the source page.",
                            anchor="w", pady=5)
        self.legend.pack(fill="x")
        self.load_page(study["name"])
        self.root.after(150, lambda: self.run("preview"))

    def center(self, event=None):
        self.image.coords("render", self.image.winfo_width()//2, self.image.winfo_height()//2)

    def select_room(self):
        for widget in self.tray.winfo_children():
            widget.configure(fg="white" if widget["value"] == self.brush.get() else INK)

    def say(self, text, issue=False):
        self.status.set(text)
        self.message.configure(fg="#9e3118" if issue else ACCENT)

    def stale(self, *args):
        self.say("The rendered view is out of date. Use Ctrl+Enter to rebuild it.")

    def load_page(self, name):
        self.original = name
        self.selected.set(name)
        self.page = deepcopy(next(d for book in self.source.values() for d in book if d["name"] == name))
        self.history = []
        self.draw()
        self.fields()
        self.say(f"{name}    ·    Select a room and click a cell. Door and stair positions update together.")

    def fields(self):
        for widget in self.settings.winfo_children():
            widget.destroy()
        self.inputs_build = {}
        options = choices(self.page)
        params = {}
        for key, value in self.page["build"].items():
            if key == "step":
                params.update({"span x": value[0], "span z": value[1]})
            else:
                params[key] = value
        if "use" not in params:
            params.setdefault("door", "local")
            params.setdefault("patio", "local")
        for i, (key, value) in enumerate(params.items()):
            column, row = (i % 2) * 2, i // 2
            variable = tk.StringVar(value=str(value))
            self.inputs_build[key] = variable
            variable.trace_add("write", self.stale)
            label(self.settings, key.title()).grid(row=row, column=column, sticky="w", pady=2)
            widget = (menu(self.settings, variable, options[key].split(), 13)
                      if key in options else ttk.Entry(self.settings, textvariable=variable, width=15))
            widget.grid(row=row, column=column+1, sticky="ew", padx=(4, 10))
            self.settings.columnconfigure(column+1, weight=1)

    def draft(self):
        draft = deepcopy(self.page)
        for key, variable in self.inputs_build.items():
            value = variable.get()
            if key.startswith("span "):
                draft["build"]["step"][int(key == "span z")] = float(value)
            elif key in choices(self.page):
                if key in draft["build"] or value != "local":
                    draft["build"][key] = value
            elif str(draft["build"][key]) != value:
                draft["build"][key] = (int if key == "base" else float)(value)
        return draft

    def locate(self):
        cols = len(self.page["ground"][0])
        rows = len(self.page["ground"])
        step = min(204 // cols, 178 // rows)
        return step, (208 - step * cols) // 2, (182 - step * rows) // 2

    def draw(self):
        step, left, top = self.locate()
        for name, grid in self.grids.items():
            grid.delete("all")
            for row, line in enumerate(self.page[name]):
                for column, char in enumerate(line):
                    x, y = left + column * step, top + row * step
                    title, fill = ROOMS[char]
                    grid.create_rectangle(x, y, x+step, y+step, outline=PAPER, fill=fill)
                    grid.create_text(x+step/2, y+step/2, fill=INK,
                                     text=title if len(title)*7+4 < step else char,
                                     font=("Segoe UI", 9, "bold"))

    def apply(self, x, y, floor):
        step, left, top = self.locate()
        col, row = (x-left)//step, (y-top)//step
        if not (0 <= row < len(self.page[floor]) and 0 <= col < len(self.page[floor][0])):
            return
        try:
            page = design.paint(self.page, floor, col, row, self.brush.get())
            if self.page != page:
                self.history.append(self.page)
                self.page = page
                self.draw()
                self.stale()
        except ValueError as exc:
            self.say(str(exc), True)

    def undo(self):
        if self.history:
            self.page = self.history.pop()
            self.draw()
            self.stale()

    def discard(self):
        try:
            if any(self.draft() == p for pages in self.source.values() for p in pages):
                return True
        except ValueError:
            pass
        return messagebox.askyesno("Plan workshop", "Discard unsaved changes to this drawing?")

    def pick(self):
        if self.future or not self.discard():
            self.selected.set(self.page["name"])
            return
        self.load_page(self.selected.get())
        self.run("preview")

    def duplicate(self):
        if self.future:
            return
        name = simpledialog.askstring("Duplicate plan", "Name of new design")
        if name and name.strip() and name.strip() not in self.names:
            self.page = dict(self.page, name=name.strip())
            self.original = None
            self.selected.set(self.page["name"])
            self.history = []
            self.say("This draft is separate from the original. Save the page to add it to the book.")
        elif name:
            self.say("Choose a new, non-empty name.", True)

    def reset(self):
        if not self.future and self.discard():
            self.load_page(self.original or self.names[0])
            self.run("preview")

    def request(self):
        width = min(2048, max(320, self.image.winfo_width() - 4))
        height = max(240, min(self.image.winfo_height() - 4, int(width * 0.73)))
        values = {key: var.get() for key, var in self.inputs.items()}
        values["variant"] = int(values["variant"])
        values["views"] = [values.pop("view")]
        return dict(values, name=self.page["name"], size=[width, height])

    def run(self, action):
        if self.future:
            self.say("Waiting for the current check to finish…")
            return
        try:
            page = self.draft()
            library, file = design.replace_page(self.source, page, self.original)
            request = self.request() if action == "preview" else None
            self.future = self.worker.submit(design.review, library, request, Path(self.temp.name))
            self.say("Checking the plans with Annex…   The first render may need a Rust build.")
            self.preview_button.configure(state="disabled")
        except ValueError as exc:
            self.say(str(exc), True)
            return

        def finish():
            if not self.future.done():
                self.root.after(70, finish)
                return
            job, self.future = self.future, None
            self.preview_button.configure(state="normal")
            try:
                result = job.result()
                if page != self.draft() or (request and request != self.request()):
                    self.say("The draft changed during the check. Run the check again.")
                elif action == "save":
                    design.save_source(self.source, library, file)
                    self.source = library
                    self.names = [d["name"] for book in library.values() for d in book]
                    self.picker.configure(values=self.names)
                    self.load_page(page["name"])
                    self.say(f"Saved {page['name']} to {file}. Rebuild the game to include the change.")
                elif action == "preview":
                    path = Path(self.temp.name) / (result["views"][0] + ".png")
                    self.photo = tk.PhotoImage(file=str(path))
                    self.image.delete("render")
                    self.image.create_image(0, 0, image=self.photo, tags="render")
                    self.center()
                    width, depth = result["parcel"]
                    left, right = result["grade"]
                    self.legend.configure(text=f"{width:.1f} × {depth:.1f} m    ·    {result['floors']} floors"
                                          f"    ·    Rise from kerb  {left:+.2f} m  /  {right:+.2f} m")
                    self.say(f"{page['name']}    ·    Ctrl+Enter to render    ·    Ctrl+Z to undo a cell"
                             "    ·    Ctrl+S to save this plan")
                else:
                    self.say(f"All {result['checked']} plans passed. No files changed.")
            except (OSError, RuntimeError, ValueError, tk.TclError) as exc:
                text = str(exc).strip()
                self.say(text.splitlines()[0][:130] if text else "Check failed", True)
                if len(text) > 130:
                    messagebox.showerror("Could not check drawing", text[-1800:])

        self.root.after(70, finish)

    def close(self):
        if not self.discard():
            return
        self.root.withdraw()
        self.worker.shutdown(wait=True)
        self.temp.cleanup()
        self.root.destroy()


def open_board(library, study):
    root = tk.Tk()
    Board(root, library, study)
    root.mainloop()
