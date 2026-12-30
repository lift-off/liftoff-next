// Gives the pages the same two message handlers that WebKit gives them on iOS. `LiftoffApp` is in WebPage.kt.
{
  const waiting = new Map();
  let last = 0;
  window.webkit = {
    messageHandlers: {
      liftoff: { postMessage: (message) => LiftoffApp.receive(message) },
      question: {
        postMessage: (question) =>
          new Promise((resolve) => {
            waiting.set(++last, resolve);
            LiftoffApp.ask(last, question);
          }),
      },
    },
  };
  window.answerQuestion = (id, answer) => {
    waiting.get(id)?.(answer);
    waiting.delete(id);
  };
}
