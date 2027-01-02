// What makes a page of Yuragi answer, without the app: the same rules as its
// player, over drawings that the app left ready.
"use strict";
(() => {
  const data = JSON.parse(document.getElementById("diagram").textContent);
  const SVG = "http://www.w3.org/2000/svg";
  const FULL = 100;
  const MOST_CHANGES = 8;
  const MOST_STEPS = 2000;
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const make = (name, attributes = {}, parent = null) => {
    const node = document.createElementNS(SVG, name);
    for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
    if (parent) parent.append(node);
    return node;
  };
  const clamp = (value, least, most) => Math.min(Math.max(value, least), most);

  // The same curve as the app: across is the time, and up is how much is done.
  const bend = (one, two, t) => 3 * (1 - t) ** 2 * t * one + 3 * (1 - t) * t * t * two + t ** 3;
  const ease = (curve, time) => {
    if (!curve || time <= 0 || time >= 1) return clamp(time, 0, 1);
    let [low, high] = [0, 1];
    for (let turn = 0; turn < 24; turn += 1) {
      const middle = (low + high) / 2;
      if (bend(curve.start[0], curve.end[0], middle) < time) low = middle; else high = middle;
    }
    return bend(curve.start[1], curve.end[1], (low + high) / 2);
  };

  class Page {
    constructor(page, index) {
      this.page = page;
      this.index = index;
      this.runs = [];
      this.tweens = new Map();
      this.shapes = new Map();
      this.lines = new Map();
      this.svg = make("svg", {
        class: "page", viewBox: page.view.join(" "), role: "group", "aria-label": page.name,
      });
      this.svg.hidden = true;
      this.svg.setAttribute("hidden", "");
      // The lanes go under everything, also under the lines.
      this.under = make("g", {}, this.svg);
      const lines = make("g", {}, this.svg);
      for (const line of page.lines) this.addLine(line, lines);
      for (const shape of page.shapes) this.addShape(shape);
      document.querySelector("main").append(this.svg);
    }

    addLine(line, parent) {
      const node = make("g", { "aria-hidden": "true" }, parent);
      this.lines.set(line.id, { ...line, node, shown: null });
    }

    addShape(shape) {
      const isLane = shape.kind.startsWith("lane");
      const node = make("g", { class: "thing" }, isLane ? this.under : this.svg);
      // Where it can be pressed, also between its lines.
      const hit = shape.does ? make("rect", { class: "hit" }, node) : null;
      const pose = make("g", { class: "pose" }, node);
      const look = make("g", {}, pose);
      const ring = make("rect", { class: "ring", rx: 8 }, node);
      const one = {
        ...shape, node, hit, pose, look, ring, at: [0, 0], swatch: "", figure: "", hidden: false, key: null,
      };
      one.first = shape.level;
      this.shapes.set(shape.id, one);
      if (shape.does) this.listen(one);
      else if (shape.name) {
        node.setAttribute("role", "img");
        node.setAttribute("aria-label", shape.name);
      }
    }

    // The mouse, the finger and the keyboard.
    listen(one) {
      const { node } = one;
      const slides = one.kind === "slider";
      node.setAttribute("tabindex", "0");
      node.setAttribute("role", slides ? "slider" : one.kind === "switch" ? "switch" : "button");
      node.setAttribute("aria-label", one.name || one.kind);
      node.classList.add(slides ? "slides" : one.moves ? "movable" : "usable");
      const place = (event) => {
        const point = new DOMPoint(event.clientX, event.clientY);
        return point.matrixTransform(this.svg.getScreenCTM().inverse());
      };
      const slide = (event) => {
        const [x, , wide] = this.frame(one);
        this.slide(one.id, clamp(((place(event).x - x) / wide) * FULL, 0, FULL));
      };
      let held = null;
      node.addEventListener("pointerdown", (event) => {
        held = { from: place(event), went: false };
        node.setPointerCapture(event.pointerId);
        if (slides) slide(event);
      });
      node.addEventListener("pointermove", (event) => {
        if (!held) return;
        if (slides) { slide(event); return; }
        if (!one.moves) return;
        const now = place(event);
        const by = [now.x - held.from.x, now.y - held.from.y];
        if (!held.went && Math.hypot(...by) < 4) return;
        held = { from: now, went: true };
        this.drag(one.id, by);
      });
      const leave = () => {
        if (held && held.went) this.drop(one.id);
        const was = held;
        held = null;
        return was;
      };
      node.addEventListener("pointerup", () => {
        const was = leave();
        if (was && !was.went && !slides) this.press(one.id);
      });
      node.addEventListener("pointercancel", leave);
      node.addEventListener("keydown", (event) => {
        const step = { ArrowRight: 5, ArrowUp: 5, ArrowLeft: -5, ArrowDown: -5 }[event.key];
        if (slides && step) {
          this.slide(one.id, clamp(one.level + step, 0, FULL));
        } else if (one.moves && step) {
          const across = event.key === "ArrowRight" || event.key === "ArrowLeft";
          const by = Math.sign(step) * 24;
          this.drag(one.id, across ? [by, 0] : [0, -by]);
          this.drop(one.id);
        } else if (event.key === "Enter" || event.key === " ") {
          this.press(one.id);
        } else return;
        event.preventDefault();
      });
    }

    start() {
      this.runs = [];
      for (const tween of this.tweens.values()) cancelAnimationFrame(tween);
      this.tweens.clear();
      this.states = new Map(this.page.groups.map((group) => [group.id, group.now]));
      for (const one of this.shapes.values()) {
        for (const moving of one.pose.getAnimations({ subtree: true })) moving.cancel();
        Object.assign(one, { at: [0, 0], swatch: "", figure: "", hidden: false, level: one.first, key: null });
        one.telling = false;
      }
      for (const one of this.shapes.values()) this.show(one, 0);
      this.showLines(0);
      for (const one of this.shapes.values()) if (one.entrance != null) this.animate(one, one.entrance);
      if (this.page.film) this.film(true);
      const all = [...this.shapes.values()];
      for (const one of all) if (one.level > 0) this.answer([[one.id, "changed"]]);
      this.answer(all.map((one) => [one.id, "started"]));
    }

    stop() {
      for (const run of this.runs) run.over = true;
      this.runs = [];
    }

    // ---- How each thing is seen

    state(one) { return one.group == null ? 0 : this.states.get(one.group) ?? 0; }

    lookOf(one) {
      const state = this.state(one);
      const levels = one.levels;
      const near = levels.reduce((best, level) =>
        Math.abs(level - one.level) < Math.abs(best - one.level) ? level : best, levels[0]);
      const tries = [
        [state, near, one.swatch, one.figure], [state, near, "", one.figure],
        [state, near, one.swatch, ""], [state, near, "", ""], [0, near, "", ""],
      ];
      const key = tries.map((parts) => parts.join("|")).find((name) => name in one.looks);
      return [key, one.looks[key]];
    }

    frame(one) {
      const [x, y, wide, tall] = one.now ? one.now.frame : [0, 0, 1, 1];
      return [x + one.at[0], y + one.at[1], wide, tall];
    }

    // Goes from how it was to how it is now, in some milliseconds.
    show(one, long, curve) {
      const [key, look] = this.lookOf(one);
      const gone = one.hidden || !look || look.away;
      const name = `${key}|${gone}`;
      if (one.key === name) return;
      const was = one.now;
      const before = one.look;
      const isNew = one.key === null;
      one.key = name;
      one.now = look || was;
      const next = make("g", {});
      next.innerHTML = gone ? "" : look.code;
      before.after(next);
      one.look = next;
      const frame = one.now.frame;
      const [x, y, wide, tall] = frame;
      for (const [side, value] of Object.entries({ x: x - 4, y: y - 4, width: wide + 8, height: tall + 8 })) {
        one.ring.setAttribute(side, value);
        if (one.hit) one.hit.setAttribute(side, value);
      }
      one.pose.style.transformOrigin = `${x + wide / 2}px ${y + tall / 2}px`;
      if (one.kind === "switch") one.node.setAttribute("aria-checked", String(one.level > 0));
      if (one.kind === "slider") one.node.setAttribute("aria-valuenow", String(Math.round(one.level)));
      one.node.style.pointerEvents = gone ? "none" : "";
      if (one.does) one.node.setAttribute("tabindex", gone ? "-1" : "0");
      if (isNew || !was || long <= 0 || still.matches) { before.remove(); return; }
      const old = was.frame;
      const fit = (from, to) => {
        const [wider, taller] = [to[2] / from[2], to[3] / from[3]];
        return `translate(${to[0] - from[0] * wider}px, ${to[1] - from[1] * taller}px) scale(${wider}, ${taller})`;
      };
      const rest = "translate(0px, 0px) scale(1, 1)";
      // Both go together along the same way, and one is seen through the other.
      const steps = Array.from({ length: 25 }, (_, step) => {
        const time = step / 24;
        const done = ease(curve, time);
        const here = old.map((side, index) => side + (frame[index] - side) * done);
        here[2] = Math.max(here[2], 0.01);
        here[3] = Math.max(here[3], 0.01);
        return { time, here };
      });
      const moves = (own) => steps.map(({ time, here }) => ({ offset: time, transform: fit(own, here) || rest }));
      const fades = (from, to, start, end) => [
        { opacity: from }, { opacity: from, offset: start }, { opacity: to, offset: end }, { opacity: to },
      ];
      before.animate(moves(old), long);
      next.animate(moves(frame), long);
      next.animate(fades(0, 1, 0.1, 0.6), long);
      before.animate(fades(1, 0, 0.4, 0.9), long).finished.catch(() => {}).then(() => before.remove());
    }

    showLines(long) {
      for (const line of this.lines.values()) {
        const [from, to] = [this.shapes.get(line.from), this.shapes.get(line.to)];
        const gone = [from, to].some((one) => !one || one.hidden || !one.now || one.now.away)
          || line.away.includes(this.state(from));
        const moved = [from, to].some((one) => one && (one.at[0] || one.at[1] || one.figure));
        const key = gone ? "gone" : moved ? "moved" : `${this.state(from)}|${this.state(to)}`;
        if (key === "moved") { this.straight(line, from, to); line.shown = key; continue; }
        if (line.shown === key) continue;
        const isNew = line.shown === null;
        line.shown = key;
        const old = [...line.node.children];
        const next = make("g", {}, line.node);
        next.innerHTML = gone ? "" : line.looks[key] ?? line.looks[Object.keys(line.looks)[0]];
        if (isNew || long <= 0 || still.matches) { old.forEach((one) => one.remove()); continue; }
        next.animate([{ opacity: 0 }, { opacity: 0, offset: 0.5 }, { opacity: 1 }], long);
        for (const one of old) {
          one.animate([{ opacity: 1 }, { opacity: 0, offset: 0.4 }, { opacity: 0 }], long)
            .finished.catch(() => {}).then(() => one.remove());
        }
      }
    }

    // Once something is in another place, its lines go straight to it.
    straight(line, from, to) {
      const [one, two] = [this.frame(from), this.frame(to)];
      const middle = ([x, y, wide, tall]) => [x + wide / 2, y + tall / 2];
      const edge = (frame, toward) => {
        const [x, y] = middle(frame);
        const [dx, dy] = [toward[0] - x, toward[1] - y];
        const reach = Math.max(Math.abs(dx) / (frame[2] / 2), Math.abs(dy) / (frame[3] / 2), 1);
        return [x + dx / reach, y + dy / reach];
      };
      const [start, end] = [edge(one, middle(two)), edge(two, middle(one))];
      const long = Math.hypot(end[0] - start[0], end[1] - start[1]) || 1;
      const way = [(end[0] - start[0]) / long, (end[1] - start[1]) / long];
      const back = [end[0] - way[0] * 10, end[1] - way[1] * 10];
      const tip = line.tip
        ? `<path fill="${line.color}" d="M${end} L${back[0] - way[1] * 5},${back[1] + way[0] * 5} L${back[0] + way[1] * 5},${back[1] - way[0] * 5}Z"/>` : "";
      const last = line.tip ? back : end;
      const gaps = { dashed: "8 6", dotted: "2 4" }[line.dash];
      const dash = gaps ? ` stroke-dasharray="${gaps}"` : "";
      line.node.innerHTML = `<g><path fill="none" stroke="${line.color}" stroke-width="2"${dash} d="M${start} L${last}"/>${tip}</g>`;
    }

    put(one) { one.node.setAttribute("transform", `translate(${one.at[0]} ${one.at[1]})`); }

    // ---- Movements

    animate(one, index) {
      const animation = data.animations[index];
      if (!animation || still.matches) return;
      const { ms, delay, frames, writes } = animation;
      const timing = { duration: ms, delay, fill: "backwards" };
      if (writes) { this.write(one, timing); return; }
      const [, , wide, tall] = one.now.frame;
      one.pose.animate(frames.map(([x, y, wider, taller, turn, opacity]) => ({
        transform: `translate(${x * wide}px, ${y * tall}px) rotate(${turn}rad) scale(${wider}, ${taller})`,
        opacity: clamp(opacity, 0, 1),
      })), timing);
    }

    // As by a hand: the line of each sign, and then its color.
    write(one, { duration, delay }) {
      const signs = [...one.look.querySelectorAll("path, text, image")];
      const late = Math.min(4 / (signs.length + 1), 0.2);
      const long = duration / ((signs.length - 1) * late + 1);
      signs.forEach((sign, index) => {
        const timing = { duration: long, delay: delay + index * late * long, fill: "backwards" };
        if (sign.tagName !== "path") { sign.animate([{ opacity: 0 }, { opacity: 1 }], timing); return; }
        const style = getComputedStyle(sign);
        const size = sign.getTotalLength();
        const hasLine = style.stroke !== "none";
        const ink = hasLine ? style.stroke : style.fill;
        const pen = hasLine ? style.strokeWidth : "1.2px";
        const fill = style.fillOpacity;
        const dash = `${size} ${size}`;
        const line = { stroke: ink, strokeWidth: pen, strokeDasharray: dash };
        sign.animate([
          { ...line, strokeDashoffset: size, fillOpacity: 0 },
          { ...line, strokeDashoffset: 0, fillOpacity: 0, offset: 0.5 },
          { ...line, strokeDashoffset: 0, fillOpacity: fill, strokeOpacity: hasLine ? 1 : 0 },
        ], timing);
      });
    }

    film(plays) {
      const { film } = this.page;
      this.played = [];
      if (still.matches) return;
      for (const [id, frames] of Object.entries(film.things)) {
        const one = this.shapes.get(Number(id));
        if (!one || !one.now) continue;
        const [, , wide, tall] = one.now.frame;
        const moving = one.pose.animate(frames.map(([x, y, wider, taller, turn, opacity]) => ({
          transform: `translate(${x * wide}px, ${y * tall}px) rotate(${turn}rad) scale(${wider}, ${taller})`,
          opacity: clamp(opacity, 0, 1),
        })), { duration: film.ms, iterations: Infinity });
        if (!plays) moving.pause();
        this.played.push(moving);
      }
    }

    travel(one, by, ms, curve) {
      const from = [...one.at];
      const goal = [from[0] + by[0], from[1] + by[1]];
      cancelAnimationFrame(this.tweens.get(one.id));
      const began = performance.now();
      const step = (now) => {
        const time = ms > 0 && !still.matches ? clamp((now - began) / ms, 0, 1) : 1;
        const done = ease(curve, time);
        one.at = from.map((side, index) => side + (goal[index] - side) * done);
        this.put(one);
        this.showLines(0);
        if (time < 1) this.tweens.set(one.id, requestAnimationFrame(step));
      };
      step(began);
    }

    // ---- What it does, as the player of the app

    group(one) {
      return one.group == null ? [one] : [...this.shapes.values()].filter((other) => other.group === one.group);
    }

    joined(from) {
      const [found, seen, waiting] = [[], new Set([from]), [from]];
      while (waiting.length) {
        const id = waiting.shift();
        for (const line of this.lines.values()) {
          if (line.from !== id || seen.has(line.to)) continue;
          seen.add(line.to);
          const one = this.shapes.get(line.to);
          if (one && one.hasLevel) found.push(line.to); else waiting.push(line.to);
        }
      }
      return found;
    }

    setLevel(id, level) {
      const one = this.shapes.get(id);
      if (!one || !one.hasLevel) return [];
      const was = one.level;
      one.level = one.kind === "switch" && level > 0 ? FULL : clamp(level, 0, FULL);
      if (one.level === was) return [];
      this.show(one, one.kind === "slider" || one.kind === "story" ? 0 : 120);
      const happened = [[id, "changed"]];
      if (was <= 0 && one.level > 0) happened.push([id, "turned_on"]);
      if (was > 0 && one.level <= 0) happened.push([id, "turned_off"]);
      return happened;
    }

    toggle(id) { return this.setLevel(id, (this.shapes.get(id)?.level ?? 0) > 0 ? 0 : FULL); }

    tell(one) {
      one.telling = !one.telling;
      if (!one.telling) return;
      if (one.level >= FULL) this.answer(this.setLevel(one.id, 0));
      let last = performance.now();
      const step = (now) => {
        if (!one.telling || shown !== this) return;
        const level = one.level + ((now - last) / one.ms) * FULL;
        last = now;
        this.answer(this.setLevel(one.id, level));
        if (one.level >= FULL) one.telling = false; else requestAnimationFrame(step);
      };
      requestAnimationFrame(step);
    }

    press(id) {
      const one = this.shapes.get(id);
      const happened = [[id, "pressed"]];
      // Apart, without giving it this page.
      if (one.web) window.open(one.web, "_blank", "noopener,noreferrer");
      if (one.kind === "story") this.tell(one);
      if (one.kind === "switch") happened.push(...this.toggle(id));
      if (one.kind === "button") {
        if (!still.matches) one.pose.animate([{ scale: 1 }, { scale: 0.95 }, { scale: 1 }], 160);
        for (const target of this.joined(id)) {
          const other = this.shapes.get(target);
          if (other.kind === "story") this.tell(other); else happened.push(...this.toggle(target));
        }
      }
      this.answer(happened);
    }

    slide(id, level) { this.answer(this.setLevel(id, level)); }

    drag(id, by) {
      for (const one of this.group(this.shapes.get(id))) {
        cancelAnimationFrame(this.tweens.get(one.id));
        one.at = [one.at[0] + by[0], one.at[1] + by[1]];
        this.put(one);
      }
      this.showLines(0);
      const busy = this.runs.some((run) => run.script.source === id && run.script.when === "dragged");
      const now = performance.now();
      if (!busy && now - (this.dragged ?? -1e9) > 200) {
        this.dragged = now;
        this.answer([[id, "dragged"]]);
      }
    }

    drop(id) { this.answer([[id, "dropped"]]); }

    answer(happened) {
      const waiting = [...happened];
      const changes = new Map();
      while (waiting.length) {
        const [id, event] = waiting.shift();
        if (event === "changed") {
          const count = (changes.get(id) ?? 0) + 1;
          changes.set(id, count);
          if (count > MOST_CHANGES) continue;
          const one = this.shapes.get(id);
          for (const target of this.joined(id)) {
            const other = this.shapes.get(target);
            const isSwitch = ["switch", "button", "lamp"].includes(one.kind);
            if (other.kind === "story" && isSwitch) {
              if (Boolean(other.telling) !== one.level > 0) this.tell(other);
            } else waiting.push(...this.setLevel(target, one.level));
          }
        }
        for (const script of this.page.scripts) {
          if (script.source !== id || script.when !== event) continue;
          const was = this.runs.find((run) => run.script === script);
          if (was) {
            was.over = true;
            this.runs = this.runs.filter((run) => run !== was);
            // It goes through the states: pressed again, it stays.
            if (was.walks) continue;
          }
          const run = { script, lists: [{ blocks: script.blocks, next: 0, left: 0 }], over: false, walks: false };
          this.runs.push(run);
          waiting.push(...this.advance(run));
        }
      }
    }

    // Goes piece by piece until one takes time.
    advance(run) {
      const happened = [];
      for (let steps = 0; ; steps += 1) {
        const list = run.lists.at(-1);
        if (!list) {
          this.runs = this.runs.filter((other) => other !== run);
          return happened;
        }
        const block = list.blocks[list.next];
        if (!block) {
          list.next = 0;
          if (list.left === Infinity) { this.wake(run, 16); return happened; }
          if (list.left <= 0) run.lists.pop(); else list.left -= 1;
          continue;
        }
        list.next += 1;
        const [[name, piece]] = Object.entries(block.kind);
        let ms = 0;
        if (name === "wait") ms = piece.seconds * 1000;
        else if (name === "repeat") { run.lists.push({ blocks: piece.blocks, next: 0, left: piece.times - 1 }); continue; }
        else if (name === "forever") { run.lists.push({ blocks: piece.blocks, next: 0, left: Infinity }); continue; }
        else if (name === "if") {
          const chosen = this.check(piece.condition) ? piece.blocks : piece.otherwise;
          if (chosen) run.lists.push({ blocks: chosen, next: 0, left: 0 });
          continue;
        } else if (name === "turn") { turn(piece.to); return happened; }
        else if (name === "move") {
          const target = this.shapes.get(piece.target);
          ms = piece.seconds * 1000;
          if (target) for (const one of this.group(target)) this.travel(one, piece.by, ms, piece.curve);
        } else if (name === "do") {
          const each = piece.effect.each_state;
          if (each) {
            const effect = { next_state: { seconds: each.seconds, curve: each.curve } };
            const blocks = [
              { kind: { do: { target: piece.target, effect } } }, { kind: { wait: { seconds: each.rests } } },
            ];
            const left = this.statesLeft(piece.target);
            if (left > 0) { run.lists.push({ blocks, next: 0, left: left - 1 }); run.walks = true; }
            continue;
          }
          const [more, takes] = this.change(piece.target, piece.effect, run.script.source);
          happened.push(...more);
          ms = takes;
        }
        if (ms <= 0 && steps < MOST_STEPS) continue;
        this.wake(run, ms);
        return happened;
      }
    }

    wake(run, ms) {
      setTimeout(() => { if (!run.over && shown === this) this.answer(this.advance(run)); }, Math.max(ms, 16));
    }

    check({ object, check }) {
      const level = this.shapes.get(object)?.level ?? 0;
      if (check === "is_on") return level > 0;
      if (check === "is_off") return level <= 0;
      if ("above" in check) return level > check.above;
      return level < check.below;
    }

    statesOf(target) {
      const one = this.shapes.get(target);
      return (one && this.page.groups.find((group) => group.id === one.group)) || null;
    }

    statesLeft(target) {
      const group = this.statesOf(target);
      if (!group) return 0;
      const after = group.states.filter((state) => state > this.states.get(group.id)).length;
      return after === 0 && group.states.length > 1 ? group.states.length : after;
    }

    goTo(target, state, { seconds, curve }) {
      const group = this.statesOf(target);
      if (!group || state == null) return [[], 0];
      this.states.set(group.id, state);
      for (const one of this.group(this.shapes.get(target))) this.show(one, seconds * 1000, curve);
      this.showLines(seconds * 1000);
      return [[], seconds * 1000];
    }

    // Says what happened, and how long it takes.
    change(target, effect, source) {
      const one = this.shapes.get(target);
      if (!one) return [[], 0];
      const [name, value] = typeof effect === "string" ? [effect, null] : Object.entries(effect)[0];
      switch (name) {
        case "turn_on": return [this.setLevel(target, FULL), 0];
        case "turn_off": return [this.setLevel(target, 0), 0];
        case "toggle": return [this.toggle(target), 0];
        case "copy": return [this.setLevel(target, this.shapes.get(source)?.level ?? 0), 0];
        case "set_level": return [this.setLevel(target, value), 0];
        case "paint": one.swatch = value; this.show(one, 0); return [[], 0];
        case "show": case "hide":
          one.hidden = name === "hide";
          this.show(one, 0);
          this.showLines(0);
          return [[], 0];
        case "animate": {
          this.animate(one, value);
          const { ms, delay } = data.animations[value] ?? { ms: 0, delay: 0 };
          return [[], ms + delay];
        }
        case "morph":
          for (const other of this.group(one)) { other.figure = String(value.into); this.show(other, value.seconds * 1000, value.curve); }
          this.showLines(value.seconds * 1000);
          return [[], value.seconds * 1000];
        case "go_to": return this.goTo(target, value.state, value);
        case "next_state": case "previous_state": {
          const group = this.statesOf(target);
          if (!group) return [[], 0];
          const place = group.states.indexOf(this.states.get(group.id));
          const next = name === "next_state" ? (place + 1) % group.states.length : place - 1;
          return this.goTo(target, group.states[next], value);
        }
        default: return [[], 0];
      }
    }
  }

  const pages = data.pages.map((page, index) => new Page(page, index));
  const nav = document.querySelector("nav");
  let shown = null;
  const buttons = pages.length > 1 ? pages.map((page) => {
    const button = document.createElement("button");
    button.textContent = page.page.name;
    button.addEventListener("click", () => open(page.index));
    nav.append(button);
    return button;
  }) : [];
  const play = document.createElement("button");
  play.addEventListener("click", () => {
    const rests = play.dataset.rests === "1";
    for (const moving of shown.played ?? []) if (rests) moving.play(); else moving.pause();
    tellPlay(!rests);
  });
  function tellPlay(rests) {
    play.dataset.rests = rests ? "1" : "0";
    play.textContent = rests ? data.words.play : data.words.pause;
  }
  function open(index) {
    if (!pages[index]) return;
    if (shown) { shown.stop(); shown.svg.setAttribute("hidden", ""); }
    shown = pages[index];
    shown.svg.removeAttribute("hidden");
    buttons.forEach((button, place) => {
      if (place === index) button.setAttribute("aria-current", "page"); else button.removeAttribute("aria-current");
    });
    play.remove();
    shown.start();
    if (shown.page.film && !still.matches) { nav.append(play); tellPlay(false); }
  }
  function turn(to) {
    const here = shown.index;
    if (to === "next") open(here + 1);
    else if (to === "before") open(here - 1);
    else open(data.pages.findIndex((page) => page.id === to.to));
  }
  open(data.first);
})();
