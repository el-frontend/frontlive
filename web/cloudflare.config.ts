// La web de Flive: un Worker sólo con estáticos. Se publica con
// `cf deploy .` desde esta carpeta (sin build ni package.json).
// El import es sólo de tipos, así que no hace falta instalar `cf` aquí.
import type { CloudflareConfig } from "cf/config";

export default {
	worker: {
		name: "flive",
		compatibilityDate: "2026-06-24",
		workersDev: true,
		domains: ["flive.elfrontend.com"],
		assets: {
			htmlHandling: "auto-trailing-slash",
			notFoundHandling: "none",
		},
	},
} satisfies CloudflareConfig;
