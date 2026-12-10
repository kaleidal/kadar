type Dialog = "account" | "plan" | "medal" | "backup" | "update" | "blind" | null;

class Dialogs {
  open = $state<Dialog>(null);

  show(dialog: Exclude<Dialog, null>) {
    this.open = dialog;
  }

  close() {
    this.open = null;
  }
}

export const dialogs = new Dialogs();
