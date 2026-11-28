// "Aggiungi a catalogo…" dai volti di Persone (people-add-to-catalog, issue #69).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import "../../i18n";
import { commandsMock, ipcMockModule } from "../../test/ipcMock";
import type { FaceView } from "../../lib/ipc";
import { useGridShortcuts } from "../../commands/gridShortcuts";
import { useCommandStore } from "../../commands/registry";
import { FaceGrid } from "./FaceGrid";

vi.mock("../../lib/ipc", () => ipcMockModule(true));
vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (k: string) => `http://thumb.localhost/${k}`,
}));

const face = (id: number, mediaId: number): FaceView => ({
  id,
  mediaId,
  bbox: [0.1, 0.1, 0.3, 0.3],
  quality: 0.9,
  qualityScore: 0.8,
  sharpness: 0.7,
  frontality: 0.9,
  sizePx: 64,
  discardReason: null,
  year: 2024,
  thumb: null,
  personId: 1,
});

// I volti 1 e 2 sono della stessa foto (10): 4 volti, 3 foto. Gli altri, una foto a testa.
const LOADED = [
  face(1, 10),
  face(2, 10),
  face(3, 11),
  face(4, 12),
  ...Array.from({ length: 116 }, (_, i) => face(i + 5, 100 + i)),
];

function Shell() {
  useGridShortcuts();
  return null;
}

function renderGrid() {
  return render(
    <QueryClientProvider client={new QueryClient()}>
      <Shell />
      <div style={{ height: 600, width: 640, display: "flex" }}>
        <FaceGrid target={{ kind: "group", id: 1 }} group={null} />
      </div>
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  localStorage.clear();
  commandsMock.groupFaces.mockResolvedValue({
    items: LOADED,
    next: null,
    total: 400,
    goodCount: 400,
    discardedCount: 0,
  } as never);
  commandsMock.faceSelection.mockResolvedValue({ count: 400, maxId: 400 });
  commandsMock.listCatalogs.mockResolvedValue([
    { catalog: { id: 3, name: "Famiglia", kind: "manual", rules: null, createdAt: 0 }, items: 10 },
  ] as never);
  commandsMock.startBulk.mockResolvedValue(9 as never);
});
afterEach(() => {
  cleanup();
  useCommandStore.setState({ commands: [] });
});

/** Sceglie un catalogo nel dialogo, dopo che l'elenco è arrivato. */
async function pickCatalog(user: ReturnType<typeof userEvent.setup>, title: string, name: string) {
  const dialog = await screen.findByRole("dialog", { name: title });
  await within(dialog).findByRole("option", { name: "Famiglia" });
  await user.click(within(dialog).getByRole("option", { name }));
}

describe("FaceGrid Aggiungi a catalogo", () => {
  it("4 volti di 3 foto: dal clic destro le 3 foto, una volta sola, nel catalogo", async () => {
    const user = userEvent.setup();
    renderGrid();
    fireEvent.click(await screen.findByTestId("face-1"));
    fireEvent.click(screen.getByTestId("face-4"), { shiftKey: true });
    fireEvent.contextMenu(screen.getByTestId("face-2"));
    await user.click(await screen.findByRole("menuitem", { name: "Aggiungi a catalogo…" }));
    await pickCatalog(user, "Aggiungi 3 foto a un catalogo", "Famiglia");
    await waitFor(() =>
      expect(commandsMock.startBulk).toHaveBeenCalledWith(
        { kind: "ids", ids: [10, 11, 12] },
        { action: "add_catalog", catalog: 3 },
        false,
      ),
    );
    // Selezione esplicita: niente richiesta al backend.
    expect(commandsMock.faceSelectionMedia).not.toHaveBeenCalled();
  });

  it("tutti i volti di una persona (Ctrl+A, oltre i caricati) dalla barra, mancanti comprese", async () => {
    const user = userEvent.setup();
    const present = Array.from({ length: 349 }, (_, i) => i + 1);
    commandsMock.faceSelectionMedia.mockResolvedValue({
      present,
      missing: ["D:/x/assente.jpg"],
      missingIds: [350],
    });
    renderGrid();
    await screen.findByTestId("face-1");
    fireEvent.keyDown(window, { key: "a", ctrlKey: true });
    const bar = await screen.findByRole("toolbar", { name: "Azioni sui volti" });
    await within(bar).findByText("400 selezionati");
    await user.click(within(bar).getByRole("button", { name: /^Altro/ }));
    await user.click(await screen.findByRole("menuitem", { name: "Aggiungi a catalogo…" }));
    await pickCatalog(user, "Aggiungi 350 foto a un catalogo", "Famiglia");
    await waitFor(() =>
      expect(commandsMock.startBulk).toHaveBeenCalledWith(
        { kind: "ids", ids: [...present, 350] },
        { action: "add_catalog", catalog: 3 },
        false,
      ),
    );
    expect(commandsMock.faceSelectionMedia).toHaveBeenCalledWith(
      { kind: "group", group: 1 },
      400,
      [],
    );
  });

  it("clic destro su un volto non selezionato: solo la sua foto", async () => {
    const user = userEvent.setup();
    renderGrid();
    fireEvent.click(await screen.findByTestId("face-5"));
    for (const id of [6, 7, 8, 9])
      fireEvent.click(screen.getByTestId(`face-${id}`), { ctrlKey: true });
    fireEvent.contextMenu(screen.getByTestId("face-3"));
    await user.click(await screen.findByRole("menuitem", { name: "Aggiungi a catalogo…" }));
    await pickCatalog(user, "Aggiungi 1 foto a un catalogo", "Famiglia");
    await waitFor(() =>
      expect(commandsMock.startBulk).toHaveBeenCalledWith(
        { kind: "ids", ids: [11] },
        { action: "add_catalog", catalog: 3 },
        false,
      ),
    );
  });

  it("Nuovo catalogo… dai volti: crea «Praga 1976» e vi aggiunge le foto", async () => {
    const user = userEvent.setup();
    commandsMock.saveCatalog.mockResolvedValue(77 as never);
    renderGrid();
    fireEvent.click(await screen.findByTestId("face-3"));
    fireEvent.click(screen.getByTestId("face-4"), { ctrlKey: true });
    fireEvent.contextMenu(screen.getByTestId("face-3"));
    await user.click(await screen.findByRole("menuitem", { name: "Aggiungi a catalogo…" }));
    await pickCatalog(user, "Aggiungi 2 foto a un catalogo", "Nuovo catalogo…");
    await user.type(
      await screen.findByRole("textbox", { name: "Nome del catalogo" }),
      "Praga 1976{Enter}",
    );
    await waitFor(() =>
      expect(commandsMock.startBulk).toHaveBeenCalledWith(
        { kind: "ids", ids: [11, 12] },
        { action: "add_catalog", catalog: 77 },
        false,
      ),
    );
    expect(commandsMock.saveCatalog).toHaveBeenCalledWith(null, "Praga 1976", "manual", null);
    // Il dialogo si chiude dopo l'aggiunta.
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });
});
