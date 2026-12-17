import { useState } from "react";
import {
  errorMessage,
  readFrontWindow,
  type Element,
  type ScreenTree,
} from "./screen";

type Reading =
  | { name: "none" }
  | { name: "done"; tree: ScreenTree; milliseconds: number }
  | { name: "failed"; message: string };

/**
 * The developer's view of what Next Step reads from the front window. It only exists in
 * `npm run tauri dev`, and reads only when Refresh is pressed.
 */
export function Inspector() {
  const [reading, setReading] = useState<Reading>({ name: "none" });
  const [busy, setBusy] = useState(false);

  async function refresh() {
    setBusy(true);
    const started = performance.now();
    try {
      const tree = await readFrontWindow();
      const milliseconds = Math.round(performance.now() - started);
      setReading({ name: "done", tree, milliseconds });
    } catch (error) {
      setReading({ name: "failed", message: errorMessage(error) });
    } finally {
      setBusy(false);
    }
  }

  return (
    <main>
      <header>
        <h1>Inspector</h1>
        <button type="button" onClick={() => void refresh()} disabled={busy}>
          Refresh
        </button>
        <p role="status">{summary(reading)}</p>
      </header>
      {reading.name === "done" && <ElementTable tree={reading.tree} />}
    </main>
  );
}

function summary(reading: Reading): string {
  switch (reading.name) {
    case "none":
      return "Use another app, then press Refresh to read its front window.";
    case "failed":
      return reading.message;
    case "done": {
      const { app, window, elements, truncated } = reading.tree;
      const parts = [
        app,
        window || "Untitled window",
        `${elements.length} elements`,
        `${reading.milliseconds} ms`,
      ];
      if (truncated) parts.push("cut short, some elements are missing");
      return parts.join(" · ");
    }
  }
}

function ElementTable({ tree }: { tree: ScreenTree }) {
  return (
    <table>
      <thead>
        <tr>
          <th scope="col">Id</th>
          <th scope="col">Role</th>
          <th scope="col">Label</th>
          <th scope="col">Frame (x, y, width × height)</th>
        </tr>
      </thead>
      <tbody>
        {tree.elements.map((element) => (
          <tr
            key={element.id}
            className={element.onScreen ? undefined : "scrolled-out"}
          >
            <td>{element.id}</td>
            <td style={{ paddingInlineStart: `${0.5 + element.depth}rem` }}>
              {element.role}
            </td>
            <td>{element.label || <em>no label</em>}</td>
            <td>{place(element)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function place({ frame, onScreen }: Element): string {
  const [x, y, width, height] = [
    frame.x,
    frame.y,
    frame.width,
    frame.height,
  ].map(Math.round);
  return `${x}, ${y}, ${width} × ${height}${onScreen ? "" : " (scrolled out)"}`;
}
