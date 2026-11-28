// Dialoghi di "Aggiungi a catalogo": nome di un catalogo nuovo (anche dal menu della
// griglia) e scelta del catalogo per chi non ha un sottomenu, come Persone
// (people-add-to-catalog D3).
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, Dialog, FormField, SearchPicker } from "../../components/ui";
import { notifyError } from "../../store/toasts";
import { NEW_CATALOG, useCatalogChoice } from "./useCatalogChoice";

/** Campo del nome e pulsante "Crea": crea il catalogo manuale e lo passa a `onCreated`. */
function useNewCatalog(onCreated: (id: number, name: string) => void) {
  const { t } = useTranslation();
  const choice = useCatalogChoice();
  const [name, setName] = useState("");
  const [error, setError] = useState("");
  const create = async () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    try {
      const id = await choice.create(trimmed);
      onCreated(id, trimmed);
    } catch (e) {
      setError(String(e));
      notifyError(e);
    }
  };
  return {
    field: (
      <form
        onSubmit={(e) => {
          e.preventDefault();
          void create();
        }}
      >
        <FormField label={t("selection.newCatalogName")} error={error || undefined}>
          <input
            className="field"
            autoFocus
            value={name}
            onChange={(e) => {
              setName(e.target.value);
              setError("");
            }}
          />
        </FormField>
      </form>
    ),
    createButton: (
      <Button variant="primary" disabled={!name.trim()} onClick={create}>
        {t("selection.newCatalogCreateBtn")}
      </Button>
    ),
  };
}

/** Nome del nuovo catalogo manuale: lo crea e lo passa a `onCreated`. */
export function NewCatalogDialog({
  open,
  onCancel,
  onCreated,
}: {
  open: boolean;
  onCancel: () => void;
  onCreated: (id: number, name: string) => void;
}) {
  const { t } = useTranslation();
  const form = useNewCatalog(onCreated);
  return (
    <Dialog
      open={open}
      onOpenChange={(o) => {
        if (!o) onCancel();
      }}
      title={t("selection.newCatalogTitle")}
      width={380}
      footer={
        <>
          <Button onClick={onCancel}>{t("common.cancel")}</Button>
          {form.createButton}
        </>
      }
    >
      {form.field}
    </Dialog>
  );
}

/**
 * Scelta del catalogo manuale per `count` foto: un catalogo dell'elenco, oppure
 * "Nuovo catalogo…", che nello stesso dialogo chiede il nome e lo crea.
 */
export function AddToCatalogDialog({
  count,
  onPick,
  onClose,
}: {
  count: number;
  onPick: (catalog: number, name: string) => void;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const choice = useCatalogChoice();
  const [naming, setNaming] = useState(false);
  const pick = (id: number, name: string) => {
    onPick(id, name);
    onClose();
  };
  const form = useNewCatalog(pick);
  return (
    <Dialog
      open
      onOpenChange={(o) => {
        if (!o) onClose();
      }}
      title={naming ? t("selection.newCatalogTitle") : t("selection.addToCatalogTitle", { count })}
      width={380}
      footer={
        <>
          <Button onClick={onClose}>{t("common.cancel")}</Button>
          {naming && form.createButton}
        </>
      }
    >
      {naming ? (
        form.field
      ) : (
        <SearchPicker
          label={t("selection.catalogSearch")}
          placeholder={t("selection.catalogSearch")}
          options={choice.options}
          emptyLabel={t("selection.noCatalogs")}
          onPick={(value) => {
            if (value === NEW_CATALOG) setNaming(true);
            else pick(Number(value), choice.nameOf(Number(value)));
          }}
        />
      )}
    </Dialog>
  );
}
