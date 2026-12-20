import { Background, Controls, type Edge, Handle, MarkerType, type Node, type NodeProps, Position, ReactFlow, ReactFlowProvider, useReactFlow } from '@xyflow/react'
import '@xyflow/react/dist/style.css'
import { memo, useEffect, useMemo, useRef, useState } from 'react'
import { abrirHasta, ALTO, ANCHO, armarMapa, type Caja, cajaDe, familia, frase } from './cajas'
import { type Analisis, type Indice, PARTES, type Seleccion } from './modelo'

type NodoCaja = Node<{ caja: Caja; luz: 'si' | 'no' | 'normal' }, 'caja'>

const VistaCaja = memo(function VistaCaja({ data: { caja, luz } }: NodeProps<NodoCaja>) {
  const parte = caja.nivel === 0 && caja.linea !== 'externo' ? PARTES[caja.linea] : null
  return (
    <div className="caja" data-linea={caja.linea} data-nivel={caja.nivel} data-luz={luz} style={{ height: ALTO[caja.nivel] }}>
      <Handle type="target" position={Position.Left} isConnectable={false} />
      <Handle type="target" position={Position.Right} id="vuelta" isConnectable={false} />
      <div>
        <strong title={caja.titulo}>{parte ? parte.nombre : caja.nivel === 0 ? 'Internet' : caja.titulo}</strong>
        {parte ? <span>{parte.simple}</span> : caja.nivel === 0 ? <span>Otros servicios</span> : null}
        {caja.detalle ? <small>{caja.detalle}</small> : null}
      </div>
      {caja.abre ? <i aria-hidden="true">{caja.abierta ? '−' : '+'}</i> : null}
      <Handle type="source" position={Position.Right} isConnectable={false} />
      <Handle type="source" position={Position.Left} id="ida" isConnectable={false} />
    </div>
  )
})
const TIPOS = { caja: VistaCaja }

interface Props { analisis: Analisis; ix: Indice; seleccion: Seleccion; tecnica: boolean; alElegir: (s: Seleccion) => void }

function Lienzo({ analisis, ix, seleccion, tecnica, alElegir }: Props) {
  const [abiertas, setAbiertas] = useState<ReadonlySet<string>>(() => new Set(abrirHasta(seleccion, ix)))
  const [tocada, setTocada] = useState<string | null>(null)
  const { setViewport, getViewport } = useReactFlow()
  const marco = useRef<HTMLDivElement>(null)
  const { cajas, trazos } = useMemo(() => armarMapa(analisis, ix, abiertas, tecnica), [analisis, ix, abiertas, tecnica])

  // Lo elegido desde otro lugar (la lista, el detalle) se abre y se enfoca en el mapa.
  const idElegido = cajaDe(seleccion)
  useEffect(() => {
    const faltan = abrirHasta(seleccion, ix)
    if (faltan.length) setAbiertas((v) => (faltan.every((x) => v.has(x)) ? v : new Set([...v, ...faltan])))
    setTocada(null)
  }, [seleccion, ix])

  const foco = tocada ?? (cajas.some((c) => c.id === idElegido) ? idElegido : null)
  const { nodos, lineas } = useMemo(() => {
    const propias = foco ? familia(cajas, foco) : new Set<string>()
    const vecinas = new Set(propias)
    for (const t of trazos) {
      if (propias.has(t.desde)) vecinas.add(t.hacia)
      if (propias.has(t.hacia)) vecinas.add(t.desde)
    }
    const deCaja = new Map(cajas.map((c) => [c.id, c]))
    const nodos: NodoCaja[] = cajas.map((caja) => ({
      id: caja.id,
      type: 'caja',
      position: { x: caja.x, y: caja.y },
      width: ANCHO,
      height: ALTO[caja.nivel],
      data: { caja, luz: !foco ? 'normal' : vecinas.has(caja.id) ? 'si' : 'no' },
      ariaLabel: [caja.titulo, caja.detalle].filter(Boolean).join(', '),
    }))
    const lineas: Edge[] = []
    for (const t of trazos) {
      const a = deCaja.get(t.desde)!
      const b = deCaja.get(t.hacia)!
      const deFoco = propias.has(t.desde) || propias.has(t.hacia)
      // Dentro de una misma columna las líneas se enciman: solo se ven al elegir una caja.
      if (a.linea === b.linea && !(t.desde === foco || t.hacia === foco)) continue
      const atras = b.x < a.x
      const misma = a.linea === b.linea
      // La frase se lee de corrido: «Front» pide datos a «APIs». Se muestra entre las partes y en lo elegido.
      const conFrase = (a.nivel === 0 && b.nivel === 0 && !foco) || deFoco
      lineas.push({
        label: conFrase ? frase(t) : undefined,
        labelShowBg: true,
        labelBgPadding: [7, 3],
        labelBgBorderRadius: 999,
        labelStyle: { fill: `var(--${b.linea})`, fontWeight: 600, fontSize: 13 },
        labelBgStyle: { fill: 'var(--hoja)', stroke: `var(--${b.linea})`, strokeWidth: 1 },
        id: t.id,
        source: t.desde,
        target: t.hacia,
        sourceHandle: atras ? 'ida' : null,
        targetHandle: atras || misma ? 'vuelta' : null,
        className: deFoco ? 'linea-viva' : foco ? 'linea-apagada' : '',
        style: {
          stroke: `var(--${b.linea})`,
          strokeWidth: a.nivel + b.nivel === 0 ? Math.min(2 + Math.log2(t.cuantas), 8) : Math.min(1.5 + Math.log2(t.cuantas) / 2, 4),
          strokeDasharray: t.confirmada ? undefined : '5 6',
        },
        markerEnd: { type: MarkerType.ArrowClosed, color: `var(--${b.linea})`, width: 14, height: 14, markerUnits: 'userSpaceOnUse' },
      })
    }
    // Las vivas se dibujan al final, encima de las apagadas, pero siempre detrás de las cajas.
    lineas.sort((a, b) => Number(a.className === 'linea-viva') - Number(b.className === 'linea-viva'))
    return { nodos, lineas }
  }, [cajas, trazos, foco])

  // Al entrar, las columnas ocupan el ancho. Después el mapa no se mueve solo: las cajas se abren hacia abajo.
  const ancho = Math.max(...cajas.map((c) => c.x + ANCHO))
  useEffect(() => {
    const w = marco.current!.clientWidth
    const zoom = Math.min(1.15, Math.max(0.42, (w - 56) / ancho))
    void setViewport({ x: Math.max(24, (w - ancho * zoom) / 2), y: 88, zoom })
    // Solo al entrar o al cambiar de proyecto.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [analisis, setViewport])

  // Lo elegido desde fuera del mapa se trae a la vista si quedó escondido.
  const elegida = cajas.find((c) => c.id === idElegido)
  const [ex, ey] = [elegida?.x, elegida?.y]
  useEffect(() => {
    if (ex === undefined || ey === undefined) return
    const { x, y, zoom } = getViewport()
    const { clientWidth: w, clientHeight: h } = marco.current!
    const [px, py] = [ex * zoom + x, ey * zoom + y]
    if (px < 0 || py < 60 || px + ANCHO * zoom > w || py + 50 * zoom > h) {
      void setViewport({ x: px < 0 || px + ANCHO * zoom > w ? w / 2 - (ex + ANCHO / 2) * zoom : x, y: h / 2 - ey * zoom, zoom }, { duration: 250 })
    }
  }, [ex, ey, idElegido, getViewport, setViewport])

  const tocar = (caja: Caja) => {
    if (caja.abre) {
      setAbiertas((v) => {
        const n = new Set(v)
        if (!n.delete(caja.id)) n.add(caja.id)
        return n
      })
    }
    if (caja.selecciona) alElegir(caja.selecciona)
    setTocada(caja.id)
  }

  return (
    <ReactFlow
      ref={marco}
      nodes={nodos}
      edges={lineas}
      nodeTypes={TIPOS}
      onNodeClick={(_, n) => tocar(n.data.caja)}
      onPaneClick={() => {
        setTocada(null)
        alElegir({ tipo: 'repo' })
      }}
      nodesDraggable={false}
      nodesConnectable={false}
      edgesFocusable={false}
      onlyRenderVisibleElements
      minZoom={0.15}
      maxZoom={1.8}
      panOnScroll
    >
      <Background gap={28} size={1.4} color="var(--linea)" />
      <Controls showInteractive={false} />
      <p className="leyenda">
        Se lee como frases: cada parte, lo que dice la línea, y la parte a la que llega. Toca una caja para abrirla y ver con qué se conecta. Con Ctrl y la rueda se acerca.
        {trazos.some((t) => !t.confirmada) ? ' La línea cortada es una conexión probable, sin confirmar.' : ''}
      </p>
    </ReactFlow>
  )
}

export default function Mapa(p: Props) {
  return (
    <ReactFlowProvider>
      <Lienzo {...p} />
    </ReactFlowProvider>
  )
}
