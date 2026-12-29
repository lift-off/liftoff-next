/** Answers the questions of `backend.ts`, which the desktop app answers with Tauri. */
declare global {
  interface MessageHandlers {
    /** Takes and gives JSON. */
    question: { postMessage(question: string): Promise<string> };
  }
}

export async function askApp<T>(command: string, values: Record<string, unknown> = {}): Promise<T> {
  const answer = await window.webkit.messageHandlers.question.postMessage(JSON.stringify({ ...values, command }));
  const { value, problem } = JSON.parse(answer) as { value: T; problem?: string };
  if (problem !== undefined) throw problem;
  return value;
}

Object.assign(window, { __TAURI__: { core: { invoke: askApp }, window: { getCurrentWindow: () => undefined } } });
