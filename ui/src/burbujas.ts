/** Las burbujas que se ven sobre el código: qué hace cada tramo y con qué se conecta. Sin React: se prueba solo. */

import { type Analisis, type Indice, type Lectura, type Linea, nombreArchivo, nombreSimple, PARTES, plural, rutaSimple, type Simbolo } from './modelo'

export type Destino = { tipo: 'archivo'; id: string; linea?: number } | { tipo: 'ruta'; id: string } | { tipo: 'tabla'; id: string }
export interface Enlace { texto: string; destino: Destino; linea: Linea | 'externo' }

export interface Burbuja {
  desde: number
  hasta: number
  titulo: string
  texto: string[]
  /** Para aprender a programar: cómo se lee lo que está escrito en el tramo. */
  aprende: string
  enlaces: Enlace[]
  /** El color de la burbuja: la parte con la que conecta, o «claude» si la escribió Claude. */
  color: Linea | 'externo' | 'claude'
  deClaude: boolean
}

type Idioma = 'js' | 'py' | 'html' | 'sql' | 'css' | 'otro'

export function idiomaDe(id: string): Idioma {
  const ext = id.slice(id.lastIndexOf('.') + 1).toLowerCase()
  if (['ts', 'tsx', 'js', 'jsx', 'mjs', 'cjs', 'mts', 'cts', 'vue', 'svelte'].includes(ext)) return 'js'
  if (ext === 'py') return 'py'
  if (['html', 'htm', 'jinja', 'j2'].includes(ext)) return 'html'
  if (ext === 'sql') return 'sql'
  if (['css', 'scss'].includes(ext)) return 'css'
  return 'otro'
}

const APRENDE: Record<string, Partial<Record<Idioma, string>> & { otro: string }> = {
  importa: {
    js: '`import` trae algo que está escrito en otro archivo para usarlo aquí, sin copiarlo.',
    py: '`import` y `from … import` traen código de otro archivo para usarlo aquí, sin copiarlo.',
    html: '`<script src>` y `<link href>` cargan otro archivo: código que da vida a la página o estilos que le dan aspecto.',
    css: '`@import` trae los estilos de otro archivo.',
    otro: 'Esta línea trae algo escrito en otro archivo para usarlo aquí.',
  },
  llama: {
    js: '`fetch` (o una función que lo envuelve, como `api.get`) manda un pedido a una dirección del servidor y espera su respuesta.',
    py: 'Aquí el código pide algo a una dirección, igual que lo haría el navegador.',
    html: '`<form action>`, `href` o `hx-get`/`hx-post` envían lo que la persona hizo o escribió a esa dirección del servidor.',
    otro: 'Aquí se manda un pedido a una dirección del servidor.',
  },
  plantilla: {
    py: '`render_template` o `TemplateResponse` arman una página HTML con los datos y se la mandan al navegador.',
    html: '`{% extends %}` o `{% include %}` reutilizan otra plantilla: así todas las páginas comparten el mismo marco.',
    otro: 'Aquí se arma una página usando otra plantilla.',
  },
  tabla: {
    sql: '`create table` crea una tabla nueva: una planilla con columnas fijas donde se guardan filas.',
    otro: 'Las palabras `select`, `insert`, `update` y `delete` son SQL, el idioma para leer y guardar en la base de datos.',
  },
  externo: { otro: 'Una dirección que empieza con `https://` lleva a un servicio que está fuera del proyecto.' },
  ruta: {
    js: '`app.get(…)` o `app.post(…)` dicen: cuando llegue un pedido a esta dirección, ejecuta esta función.',
    py: 'El `@app.get(…)` o `@router.post(…)` que está encima de la función la conecta con una dirección.',
    otro: 'Este tramo se ejecuta cuando llega un pedido a esa dirección.',
  },
}

const PIEZAS: Record<string, { que: string; aprende: Partial<Record<Idioma, string>> & { otro: string } }> = {
  'función': {
    que: 'Una función es una receta con nombre: se escribe una vez y se usa donde haga falta.',
    aprende: {
      js: '`function nombre() { … }` o `const nombre = () => …` crean una función. Lo que va entre `{ }` es lo que hace.',
      py: '`def nombre():` crea una función. Lo que va con sangría debajo es lo que hace.',
      otro: 'Aquí se define una función: un conjunto de pasos con nombre.',
    },
  },
  componente: {
    que: 'Un componente es un pedazo de pantalla que se arma una vez y se reutiliza, como una pieza de Lego.',
    aprende: { js: 'Una función que devuelve etiquetas como `<div>` o `<button>` es un componente de React: describe cómo se ve esa parte.', otro: 'Aquí se define un pedazo de pantalla.' },
  },
  clase: {
    que: 'Una clase es un molde: describe cómo es una cosa y qué puede hacer.',
    aprende: { py: '`class Nombre:` crea un molde. Las funciones de adentro son lo que ese molde sabe hacer.', js: '`class Nombre { … }` crea un molde con datos y acciones.', otro: 'Aquí se define un molde.' },
  },
  tabla: {
    que: 'Aquí se crea una tabla: una planilla donde se guarda información en filas y columnas.',
    aprende: { sql: '`create table nombre (…)` crea la tabla. Cada línea de adentro es una columna con su tipo de dato.', otro: 'Aquí se describe una tabla de la base de datos.' },
  },
  tipo: {
    que: 'Un tipo describe la forma que deben tener los datos, para que el programa avise si algo no encaja.',
    aprende: { js: '`type` e `interface` describen la forma de los datos. No hacen nada al ejecutarse: ayudan a no equivocarse.', otro: 'Aquí se describe la forma de unos datos.' },
  },
  dato: {
    que: 'Un valor con nombre que otras partes del archivo usan.',
    aprende: { js: '`const nombre = …` guarda un valor con nombre. `const` quiere decir que no se va a reemplazar.', py: '`nombre = …` guarda un valor con nombre para usarlo después.', otro: 'Aquí se guarda un valor con nombre.' },
  },
}

const PARTE_DE = (ix: Indice, id: string): Linea | 'externo' => ix.archivo.get(id)?.parte ?? 'otros'

function enlaceArchivo(ix: Indice, id: string, tecnica: boolean, linea?: number): Enlace {
  return { texto: tecnica ? id : nombreSimple(id), destino: { tipo: 'archivo', id, linea }, linea: PARTE_DE(ix, id) }
}

/** Lo que se sabe sin preguntar a nadie: conexiones, direcciones que atiende y piezas del archivo. */
export function burbujasLocales(a: Analisis, ix: Indice, id: string, tecnica: boolean): Burbuja[] {
  const f = ix.archivo.get(id)
  if (!f) return []
  const idioma = idiomaDe(id)
  const aprende = (k: string) => APRENDE[k]?.[idioma] ?? APRENDE[k]?.otro ?? ''
  const nombre = (x: string) => (tecnica ? x : nombreSimple(x))
  const lista: Burbuja[] = []
  const nueva = (b: Omit<Burbuja, 'deClaude'>) => lista.push({ ...b, deClaude: false })

  const lo_usan = [...new Map((ix.llegan.get(id) ?? []).filter((c) => ix.archivo.has(c.desde)).map((c) => [c.desde, c])).values()]
  if (lo_usan.length) {
    nueva({
      desde: 1, hasta: 1, color: f.parte, aprende: '',
      titulo: lo_usan.length === 1 ? 'Un archivo usa este' : `${lo_usan.length} archivos usan este`,
      texto: ['Lo que está escrito aquí se usa desde otros lugares del proyecto. Toca uno para ver desde dónde.'],
      enlaces: lo_usan.slice(0, 12).map((c) => enlaceArchivo(ix, c.desde, tecnica, c.linea || undefined)),
    })
  }

  // Lo que sale de este archivo, agrupado por línea: una línea puede traer o pedir varias cosas.
  const salen = (ix.salen.get(id) ?? []).filter((c) => c.linea > 0)
  for (const [linea, grupo] of Map.groupBy(salen, (c) => c.linea)) {
    const c = grupo[0]
    const enlaces: Enlace[] = []
    let titulo = ''
    let texto = ''
    for (const x of grupo) {
      const ruta = ix.ruta.get(x.hacia)
      if (x.tipo === 'llama' && ruta) {
        enlaces.push({ texto: tecnica ? ruta.id : rutaSimple(ruta), destino: { tipo: 'ruta', id: ruta.id }, linea: 'apis' })
        enlaces.push(enlaceArchivo(ix, ruta.archivo, tecnica, ruta.linea))
      } else if (x.tipo === 'tabla') enlaces.push({ texto: x.hacia, destino: { tipo: 'tabla', id: x.hacia }, linea: 'datos' })
      else if (x.tipo === 'externo') enlaces.push({ texto: x.hacia, destino: { tipo: 'archivo', id }, linea: 'externo' })
      else if (ix.archivo.has(x.hacia)) enlaces.push(enlaceArchivo(ix, x.hacia, tecnica))
    }
    const ruta = ix.ruta.get(c.hacia)
    switch (c.tipo) {
      case 'importa':
        titulo = `Trae piezas de ${nombre(c.hacia)}`
        texto = grupo.length > 1 ? `Usa código de ${grupo.length} archivos.` : 'Usa código que está escrito en otro archivo.'
        break
      case 'llama':
        titulo = ruta ? `Pide al servidor: ${tecnica ? ruta.id : rutaSimple(ruta)}${grupo.length > 1 ? ` y ${grupo.length - 1} más` : ''}` : 'Pide algo al servidor'
        texto = ruta ? `El pedido llega a la API y lo atiende ${nombre(ruta.archivo)}.` : 'No se encontró qué archivo atiende este pedido.'
        break
      case 'plantilla':
        titulo = `Usa la plantilla ${nombre(c.hacia)}`
        texto = 'Arma la página con otra plantilla del proyecto.'
        break
      case 'tabla':
        titulo = `Usa la tabla ${grupo.map((x) => x.hacia).join(', ')}`
        texto = 'Lee o guarda información en la base de datos.'
        break
      case 'externo':
        titulo = `Se conecta a ${c.hacia}`
        texto = 'Usa un servicio que está fuera del proyecto.'
        break
    }
    const dudosas = grupo.filter((x) => !x.confirmada).length
    if (dudosas) texto += dudosas === grupo.length ? ' Es una conexión probable: no se pudo confirmar.' : ' Algunas son probables: no se pudieron confirmar.'
    const color: Burbuja['color'] = c.tipo === 'llama' ? 'apis' : c.tipo === 'tabla' ? 'datos' : c.tipo === 'externo' ? 'externo' : (enlaces[0]?.linea ?? f.parte)
    nueva({ desde: linea, hasta: linea, titulo, texto: [texto], aprende: aprende(c.tipo), enlaces, color })
  }

  for (const r of a.rutas.filter((r) => r.archivo === id)) {
    const llaman = (ix.llegan.get(r.id) ?? []).filter((c) => c.tipo === 'llama')
    nueva({
      desde: r.linea, hasta: Math.max(r.linea, r.fin), color: 'apis', aprende: aprende('ruta'),
      titulo: `Atiende: ${tecnica ? r.id : rutaSimple(r)}`,
      texto: [
        `Cuando alguien pide ${r.metodo} ${r.camino}, se ejecuta este tramo.`,
        llaman.length ? '' : 'Ningún archivo del proyecto la usa a la vista.',
        r.tablas.length ? `Usa la información de: ${r.tablas.join(', ')}.` : '',
      ].filter(Boolean),
      enlaces: [
        { texto: 'Ver su recorrido', destino: { tipo: 'ruta', id: r.id }, linea: 'apis' },
        ...llaman.slice(0, 6).map((c) => enlaceArchivo(ix, c.desde, tecnica, c.linea || undefined)),
      ],
    })
  }

  // Las piezas que no quedaron dentro de una ruta.
  const ocupado = (s: Simbolo) => lista.some((b) => b.desde <= s.linea && s.linea <= b.hasta && b.hasta > b.desde)
  for (const s of f.simbolos) {
    const p = PIEZAS[s.tipo]
    if (!p || ocupado(s)) continue
    nueva({
      desde: s.linea, hasta: Math.max(s.linea, s.fin), color: s.tipo === 'tabla' ? 'datos' : f.parte,
      titulo: `${s.tipo.charAt(0).toUpperCase()}${s.tipo.slice(1)} ${s.nombre}`,
      texto: [p.que], aprende: p.aprende[idioma] ?? p.aprende.otro, enlaces: [],
    })
  }
  return ordenar(lista)
}

/** En orden de arriba abajo. Si dos empiezan en la misma línea, se juntan en una burbuja. */
function ordenar(lista: Burbuja[]): Burbuja[] {
  const juntas: Burbuja[] = []
  // En la misma línea, manda lo que hace esa línea; «quién usa este archivo» queda como texto extra.
  for (const b of lista.toSorted((x, y) => x.desde - y.desde || Number(!x.aprende) - Number(!y.aprende) || y.hasta - x.hasta)) {
    const antes = juntas.at(-1)
    if (antes && antes.desde === b.desde) {
      antes.hasta = Math.max(antes.hasta, b.hasta)
      antes.texto.push(`${b.titulo}. ${b.texto.join(' ')}`)
      antes.enlaces.push(...b.enlaces.filter((e) => !antes.enlaces.some((x) => x.texto === e.texto)))
      if (!antes.aprende) antes.aprende = b.aprende
    } else juntas.push({ ...b, texto: [...b.texto], enlaces: [...b.enlaces] })
  }
  return juntas
}

/** Los pasos de Claude, con las conexiones que caen dentro de cada tramo para poder ir a ellas. */
export function burbujasDeClaude(lectura: Lectura, locales: Burbuja[]): Burbuja[] {
  return lectura.pasos.map((p) => {
    const dentro = locales.filter((b) => b.desde >= p.desde && b.desde <= p.hasta)
    const enlaces = [...new Map(dentro.flatMap((b) => b.enlaces).map((e) => [e.texto, e])).values()]
    return { desde: p.desde, hasta: p.hasta, titulo: p.titulo, texto: [p.explica], aprende: p.como_se_escribe, enlaces, color: 'claude', deClaude: true }
  })
}

/** Lo que se sabe del archivo sin Claude, en una o dos frases. */
export function resumenDeArchivo(a: Analisis, ix: Indice, id: string): string {
  const f = ix.archivo.get(id)
  if (!f) return ''
  const salen = ix.salen.get(id) ?? []
  const contar = (tipo: string) => new Set(salen.filter((c) => c.tipo === tipo).map((c) => c.hacia)).size
  const usan = new Set((ix.llegan.get(id) ?? []).filter((c) => ix.archivo.has(c.desde)).map((c) => c.desde)).size
  const atiende = a.rutas.filter((r) => r.archivo === id).length
  const partes = [
    contar('importa') ? `usa ${plural(contar('importa'), 'archivo', 'archivos')} del proyecto` : '',
    contar('llama') ? `pide ${plural(contar('llama'), 'dirección', 'direcciones')} al servidor` : '',
    atiende ? `atiende ${plural(atiende, 'dirección', 'direcciones')}` : '',
    contar('plantilla') ? `arma la página con ${plural(contar('plantilla'), 'plantilla', 'plantillas')}` : '',
    contar('tabla') ? `usa ${plural(contar('tabla'), 'tabla', 'tablas')} de datos` : '',
    contar('externo') ? `se conecta a ${plural(contar('externo'), 'servicio de afuera', 'servicios de afuera')}` : '',
    usan ? `lo usan ${plural(usan, 'archivo', 'archivos')}` : '',
  ].filter(Boolean)
  const que = f.es_pantalla ? 'Es una pantalla: algo que la persona ve y usa.' : `Es parte de ${PARTES[f.parte].nombre}: ${f.motivo.charAt(0).toLowerCase()}${f.motivo.slice(1)}.`
  return `${que}${partes.length ? ` ${new Intl.ListFormat('es').format(partes).replace(/^./, (x) => x.toUpperCase())}.` : ''}`
}

/** Un buen archivo para empezar a leer: la pantalla que más se conecta, o el archivo más conectado. */
export function archivosParaEmpezar(a: Analisis, ix: Indice, cuantos = 3): string[] {
  const peso = (id: string) => (ix.salen.get(id)?.length ?? 0) + (ix.llegan.get(id)?.length ?? 0)
  const codigo = a.archivos.filter((f) => f.lineas > 0 && !f.sensible && ['front', 'back', 'datos'].includes(f.parte))
  const pantallas = codigo.filter((f) => f.es_pantalla).toSorted((x, y) => peso(y.id) - peso(x.id))
  const resto = codigo.filter((f) => !f.es_pantalla).toSorted((x, y) => peso(y.id) - peso(x.id) || nombreArchivo(x.id).localeCompare(nombreArchivo(y.id)))
  return [...pantallas.slice(0, 1), ...resto, ...pantallas.slice(1)].slice(0, cuantos).map((f) => f.id)
}
