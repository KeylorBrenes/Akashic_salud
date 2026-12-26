// Las etiquetas de cada prueba: la del ítem y la del criterio.
export const etiquetasDe = (item: string) => (criterio: string) => ({
  tag: [`@${item}`, `@${item}-${criterio}`],
});
