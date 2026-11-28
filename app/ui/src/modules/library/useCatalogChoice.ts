// Scelta di un catalogo manuale per "Aggiungi a catalogo": elenco da cercare, con
// "Nuovo catalogo…" in fondo, e creazione di un catalogo nuovo. Condivisa dal menu della
// griglia della Libreria e dal dialogo di Persone (people-add-to-catalog D3).
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { commands, isTauri } from "../../lib/ipc";

/** Valore dell'opzione "Nuovo catalogo…" nell'elenco. */
export const NEW_CATALOG = "new";

export function useCatalogChoice() {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const catalogs = useQuery({
    queryKey: ["catalogs"],
    queryFn: commands.listCatalogs,
    enabled: isTauri(),
  });
  const manual = (catalogs.data ?? [])
    .map((c) => c.catalog)
    .filter((c) => c.kind === "manual" && !c.system)
    .sort((a, b) => a.name.localeCompare(b.name));
  const options = [
    ...manual.map((c) => ({ value: String(c.id), label: c.name })),
    { value: NEW_CATALOG, label: t("selection.newCatalogMenu") },
  ];
  return {
    catalogs,
    options,
    /** Nome di un catalogo manuale dell'elenco. */
    nameOf: (id: number) => manual.find((c) => c.id === id)?.name ?? "",
    /** Crea un catalogo manuale vuoto e ne restituisce l'id. */
    create: async (name: string) => {
      const id = await commands.saveCatalog(null, name, "manual", null);
      await qc.invalidateQueries({ queryKey: ["catalogs"] });
      return id;
    },
  };
}
