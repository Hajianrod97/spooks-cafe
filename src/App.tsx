import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Task } from "./types";
import { AlertNote } from "./AlertNote";
import { Chalkboard } from "./cafe/Chalkboard";
import { Scene } from "./cafe/Scene";
import { MusicBar } from "./MusicBar";
import { NotePrompt } from "./NotePrompt";
import { IS_MOBILE } from "./platform";
import { SessionsDialog } from "./SessionsDialog";
import { SettingsDialog } from "./SettingsDialog";
import { ShopDialog } from "./cafe/ShopDialog";
import { TaskEditor } from "./TaskEditor";
import { useMusic } from "./useMusic";
import { useShop } from "./useShop";
import { useTimer } from "./useTimer";
import { useWeeklyProgress } from "./useWeeklyProgress";
import "./App.css";

function App() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [error, setError] = useState("");
  const [editing, setEditing] = useState<Task | "new" | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [showSessions, setShowSessions] = useState(false);
  const [showShop, setShowShop] = useState(false);
  const { timer, tickError } = useTimer();
  // One subscription shared by the music bar and Spook's notes.
  const music = useMusic();
  // Shared by the scene (hat, decorations, balance), the shop and the to-do list.
  const shop = useShop();
  const { progress, reload: reloadProgress } = useWeeklyProgress(timer?.phase);

  const loadTasks = useCallback(() => {
    invoke<Task[]>("list_tasks").then(setTasks, (e) => setError(String(e)));
  }, []);
  useEffect(loadTasks, [loadTasks]);

  const call = (cmd: string, args?: Record<string, unknown>) =>
    invoke(cmd, args).then(
      () => setError(""),
      (e) => setError(String(e)),
    );

  if (!timer) return null;
  const inFocus = timer.phase === "focus";
  const onBreak = timer.phase === "shortBreak" || timer.phase === "longBreak";
  // Defaults to the last task used, matching the menu bar's "Start focus". Either may since
  // have been archived, so only ids still in the list count.
  const isListed = (id: number | null) => tasks.some((t) => t.id === id);
  const activeTaskId = inFocus ? timer.taskId : ([selectedId, timer.taskId].find(isListed) ?? null);
  const activeTask = tasks.find((t) => t.id === activeTaskId);

  return (
    <main className={IS_MOBILE ? "mobile" : undefined}>
      <Scene
        timer={timer}
        task={activeTask}
        onAction={call}
        onSettings={() => setShowSettings(true)}
        // The phone has no music (it drives the Mac's Spotify and a hidden YouTube window), so
        // Spook wears no notes and the TV stays the drawn prop.
        music={IS_MOBILE ? null : music.music}
        shop={shop}
        onShop={() => setShowShop(true)}
        onError={(e) => setError(String(e))}
      />

      <div className="below">
        {onBreak && <NotePrompt />}
        {!IS_MOBILE && <MusicBar {...music} />}
        {IS_MOBILE && <AlertNote phase={timer.phase} />}

        {(error || tickError) && <p className="error">{error || tickError}</p>}

        <Chalkboard
          phase={timer.phase}
          todoBeansLeft={shop.shop?.todoBeansLeft}
          tasks={tasks}
          progress={progress}
          activeTaskId={activeTaskId}
          locked={inFocus}
          onPick={setSelectedId}
          onEdit={setEditing}
          onAdd={() => setEditing("new")}
          onSessions={() => setShowSessions(true)}
        />
      </div>

      {editing && (
        <TaskEditor
          task={editing === "new" ? null : editing}
          canArchive={!(inFocus && editing !== "new" && editing.id === timer.taskId)}
          onClose={() => setEditing(null)}
          onSaved={() => {
            setEditing(null);
            loadTasks();
          }}
        />
      )}
      {showSettings && <SettingsDialog onClose={() => setShowSettings(false)} />}
      {showShop && shop.shop && <ShopDialog shop={shop} onClose={() => setShowShop(false)} />}
      {showSessions && (
        <SessionsDialog tasks={tasks} onClose={() => setShowSessions(false)} onChanged={reloadProgress} />
      )}
    </main>
  );
}

export default App;
