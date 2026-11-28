import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import "../../i18n";
import { commandsMock, ipcMockModule } from "../../test/ipcMock";
import { checkedCleanup } from "../../test/a11y";
import { AddToCatalogDialog } from "./AddToCatalogDialog";

vi.mock("../../lib/ipc", () => ipcMockModule(true));
afterEach(checkedCleanup());

const onPick = vi.fn();
const onClose = vi.fn();

beforeEach(() => {
  vi.clearAllMocks();
  commandsMock.listCatalogs.mockResolvedValue([
    { catalog: { id: 3, name: "Famiglia", kind: "manual", rules: null, createdAt: 0 }, items: 10 },
    { catalog: { id: 4, name: "Smart", kind: "smart", rules: null, createdAt: 0 }, items: 2 },
  ] as never);
});

const renderDialog = () =>
  render(
    <QueryClientProvider client={new QueryClient()}>
      <AddToCatalogDialog count={3} onPick={onPick} onClose={onClose} />
    </QueryClientProvider>,
  );

it("sceglie un catalogo manuale esistente (gli smart non compaiono)", async () => {
  const user = userEvent.setup();
  renderDialog();
  expect(
    await screen.findByRole("dialog", { name: "Aggiungi 3 foto a un catalogo" }),
  ).toBeVisible();
  expect(await screen.findByRole("option", { name: "Famiglia" })).toBeInTheDocument();
  expect(screen.queryByRole("option", { name: "Smart" })).toBeNull();
  await user.click(screen.getByRole("option", { name: "Famiglia" }));
  expect(onPick).toHaveBeenCalledWith(3, "Famiglia");
  expect(onClose).toHaveBeenCalled();
});

it("Nuovo catalogo… chiede il nome, lo crea e lo sceglie", async () => {
  const user = userEvent.setup();
  commandsMock.saveCatalog.mockResolvedValue(77 as never);
  renderDialog();
  // Prima l'elenco: quando arrivano i cataloghi le righe si rimontano.
  await screen.findByRole("option", { name: "Famiglia" });
  await user.click(screen.getByRole("option", { name: "Nuovo catalogo…" }));
  await user.type(await screen.findByRole("textbox"), "Praga 1976{Enter}");
  expect(commandsMock.saveCatalog).toHaveBeenCalledWith(null, "Praga 1976", "manual", null);
  expect(onPick).toHaveBeenCalledWith(77, "Praga 1976");
  expect(onClose).toHaveBeenCalled();
});

it("nome già usato: l'errore resta nel dialogo e nulla viene aggiunto", async () => {
  const user = userEvent.setup();
  commandsMock.saveCatalog.mockRejectedValue("Esiste già un catalogo «Famiglia»");
  renderDialog();
  // Prima l'elenco: quando arrivano i cataloghi le righe si rimontano.
  await screen.findByRole("option", { name: "Famiglia" });
  await user.click(screen.getByRole("option", { name: "Nuovo catalogo…" }));
  await user.type(await screen.findByRole("textbox"), "Famiglia{Enter}");
  expect(await screen.findByText("Esiste già un catalogo «Famiglia»")).toBeInTheDocument();
  expect(onPick).not.toHaveBeenCalled();
  expect(onClose).not.toHaveBeenCalled();
});
