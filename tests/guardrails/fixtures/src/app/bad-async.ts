export function bad(save: () => Promise<void>, button: HTMLButtonElement) {
  save();
  button.addEventListener("click", async () => {
    await save();
  });
}
