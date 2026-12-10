class IntegrationStore {
  open = $state(false);

  openDialog() {
    this.open = true;
  }

  closeDialog() {
    this.open = false;
  }
}

export const integration = new IntegrationStore();
