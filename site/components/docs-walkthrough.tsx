'use client';

import { useEffect, useRef, useState } from 'react';
import { DIAGRAMS, type DiagramEdge, type DiagramNode, type PacketTone } from '@/lib/diagrams';

const STEP_MS = 5500;

function edgeStroke(tone: PacketTone): string {
  switch (tone) {
    case 'control':
      return 'var(--diag-control)';
    case 'traffic':
      return 'var(--diag-traffic)';
    case 'storage':
      return 'var(--diag-storage)';
    case 'security':
      return 'var(--diag-security)';
  }
}

function NodeCard({ node }: { node: DiagramNode }) {
  const toneClass = node.tone ? `diag-node-${node.tone}` : 'diag-node-default';
  const chips = node.chips ?? [];
  return (
    <g className={`diag-node ${toneClass}`} transform={`translate(${node.x}, ${node.y})`}>
      <rect className="diag-node-bg" width={node.w} height={node.h} rx={12} ry={12} />
      <text className="diag-node-title" x={12} y={24}>
        {node.title}
      </text>
      {node.badge && (
        <g transform={`translate(${node.w - 10}, 10)`}>
          <rect
            className="diag-badge-bg"
            x={-(node.badge.length * 6.3 + 14)}
            y={0}
            width={node.badge.length * 6.3 + 14}
            height={19}
            rx={9.5}
          />
          <text
            className="diag-badge-text"
            x={-(node.badge.length * 6.3 + 14) / 2}
            y={13}
            textAnchor="middle"
          >
            {node.badge}
          </text>
        </g>
      )}
      <text className="diag-node-sub" x={12} y={43}>
        {node.subtitle}
      </text>
      {chips.length > 0 && (
        <g transform={`translate(12, ${node.h - 27})`}>
          {chips.slice(0, 2).map((chip, idx) => {
            const xOffset = idx === 0 ? 0 : Math.min(node.w - 94, chips[0].length * 6.2 + 22);
            const chipW = Math.min(node.w - 24 - xOffset, chip.length * 6.2 + 14);
            if (chipW < 34) return null;
            return (
              <g key={chip} transform={`translate(${xOffset}, 0)`}>
                <rect className="diag-chip-bg" width={chipW} height={18} rx={5} />
                <text className="diag-chip-text" x={chipW / 2} y={12.5} textAnchor="middle">
                  {chip}
                </text>
              </g>
            );
          })}
        </g>
      )}
    </g>
  );
}

function AnimatedEdge({
  edge,
  animate,
}: {
  edge: DiagramEdge;
  animate: boolean;
}) {
  const color = edgeStroke(edge.tone);
  const pathId = `diag-path-${edge.id}`;
  return (
    <g className="diag-edge">
      <path
        id={pathId}
        d={edge.d}
        fill="none"
        stroke={color}
        strokeWidth={edge.active ? 2.25 : 1.5}
        strokeOpacity={edge.active ? 0.85 : 0.35}
        strokeDasharray={edge.dashed ? '5 5' : edge.active ? '6 4' : undefined}
        className={animate && edge.active && !edge.dashed ? (edge.reverse ? 'diag-flow-rev' : 'diag-flow') : undefined}
      />
      {animate && edge.packet && (
        <circle r={4.5} fill={color} className="diag-packet">
          <animateMotion
            dur="1.8s"
            repeatCount="indefinite"
            keyPoints={edge.reverse ? '1;0' : '0;1'}
            keyTimes="0;1"
            calcMode="linear"
            path={edge.d}
          />
        </circle>
      )}
      {edge.label && edge.labelX !== undefined && edge.labelY !== undefined && (
        <g transform={`translate(${edge.labelX}, ${edge.labelY})`}>
          <rect
            className="diag-edge-label-bg"
            x={-(edge.label.length * 3.5 + 8)}
            y={-10}
            width={edge.label.length * 7 + 16}
            height={17}
            rx={6}
          />
          <text className="diag-edge-label" x={0} y={2} textAnchor="middle">
            {edge.label}
          </text>
        </g>
      )}
    </g>
  );
}

export function DocsWalkthrough({ id }: { id: string }) {
  const spec = DIAGRAMS[id];
  const [index, setIndex] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [reduced, setReduced] = useState(true);
  const [visible, setVisible] = useState(true);
  const [tickKey, setTickKey] = useState(0);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    const syncMotion = () => {
      setReduced(mq.matches);
      if (mq.matches) {
        setPlaying(false);
      } else {
        setPlaying(true);
      }
    };
    syncMotion();
    mq.addEventListener('change', syncMotion);

    const el = rootRef.current;
    if (!el || typeof IntersectionObserver === 'undefined') {
      return () => mq.removeEventListener('change', syncMotion);
    }
    const observer = new IntersectionObserver(
      ([entry]) => setVisible(entry.isIntersecting),
      { threshold: 0.25 },
    );
    observer.observe(el);
    return () => {
      observer.disconnect();
      mq.removeEventListener('change', syncMotion);
    };
  }, []);

  useEffect(() => {
    if (!spec || !playing || !visible || reduced) return;
    const timer = window.setTimeout(() => {
      setIndex((prev) => (prev + 1) % spec.steps.length);
      setTickKey((k) => k + 1);
    }, STEP_MS);
    return () => window.clearTimeout(timer);
  }, [spec, playing, visible, reduced, index]);

  if (!spec) return null;

  const step = spec.steps[index];
  const last = spec.steps.length - 1;
  const animate = !reduced && visible;

  function choose(next: number) {
    setIndex(next);
    setTickKey((k) => k + 1);
  }

  return (
    <section
      ref={rootRef}
      className="diag-shell not-prose"
      aria-label={spec.heading}
    >
      <div className="diag-head">
        <div>
          <span className="diag-eyebrow">{spec.eyebrow}</span>
          <h3 className="diag-heading">{spec.heading}</h3>
        </div>
        <p className="diag-summary">{spec.summary}</p>
      </div>

      <div className="diag-frame">
        <div className="diag-bar">
          <div className="diag-steps" role="tablist" aria-label="Walkthrough steps">
            {spec.steps.map((item, idx) => {
              const active = idx === index;
              const done = idx < index;
              return (
                <button
                  key={item.name}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  aria-pressed={active}
                  className="diag-step-btn"
                  onClick={() => choose(idx)}
                >
                  <span className="diag-track" data-complete={done ? 'true' : 'false'}>
                    {active && playing && visible && !reduced && (
                      <span
                        key={`${index}-${tickKey}`}
                        className="diag-clock"
                        style={{ animationDuration: `${STEP_MS}ms` }}
                      />
                    )}
                    {active && (!playing || reduced) && (
                      <span className="diag-clock-static" />
                    )}
                  </span>
                  <span className="diag-num" data-done={done ? 'true' : 'false'}>
                    {done ? '✓' : String(idx + 1).padStart(2, '0')}
                  </span>
                  <span className="diag-step-name">{item.name}</span>
                </button>
              );
            })}
          </div>
          <div className="diag-controls">
            <button
              type="button"
              className="diag-ctrl-btn"
              aria-label="Previous step"
              disabled={index === 0}
              onClick={() => choose(Math.max(0, index - 1))}
            >
              ←
            </button>
            <button
              type="button"
              className="diag-ctrl-btn diag-play-btn"
              aria-pressed={playing}
              onClick={() => {
                setPlaying((p) => !p);
                setTickKey((k) => k + 1);
              }}
            >
              {playing ? '❚❚ Pause' : '▶ Play'}
            </button>
            <button
              type="button"
              className="diag-ctrl-btn"
              aria-label="Next step"
              disabled={index === last}
              onClick={() => choose(Math.min(last, index + 1))}
            >
              →
            </button>
          </div>
        </div>

        <div className="diag-canvas">
          <div className="diag-zone-headers">
            <span>{spec.leftZoneLabel}</span>
            <span>{spec.rightZoneLabel}</span>
            <span className="diag-zone-tag">{spec.rightZoneTag}</span>
          </div>

          <svg
            className="diag-svg"
            viewBox="0 0 800 220"
            role="img"
            aria-label={`${step.title}: ${step.copy}`}
          >
            {/* Subtle zone backdrops */}
            <rect className="diag-zone-box" x={12} y={14} width={220} height={192} rx={14} />
            <rect className="diag-zone-box diag-zone-infra" x={252} y={14} width={536} height={192} rx={14} />

            {step.edges.map((edge) => (
              <AnimatedEdge key={`${index}-${edge.id}`} edge={edge} animate={animate} />
            ))}
            {step.nodes.map((node) => (
              <NodeCard key={`${index}-${node.id}`} node={node} />
            ))}
          </svg>

          <div className="diag-legend-row">
            <div className="diag-legend">
              {spec.legend.map(([tone, label]) => (
                <span key={label} className="diag-legend-item">
                  <span className={`diag-dot diag-dot-${tone}`} />
                  {label}
                </span>
              ))}
            </div>
            <span className="diag-banner">{step.statusBanner}</span>
          </div>
        </div>

        <div className="diag-footer">
          <div>
            <span className="diag-foot-label">
              STEP {index + 1} OF {spec.steps.length}
            </span>
            <h4 className="diag-foot-title">{step.title}</h4>
            <p className="diag-foot-copy">{step.copy}</p>
          </div>
          <div>
            <span className="diag-foot-label">WHY IT MATTERS</span>
            <p className="diag-foot-copy">{step.why}</p>
          </div>
          <div>
            <span className="diag-foot-label">API / TOOL CALLS</span>
            <div className="diag-calls">
              {step.calls.map((call) => (
                <code key={call} className="diag-call-pill">
                  {call}
                </code>
              ))}
            </div>
            <div className="diag-result">✓ {step.result}</div>
          </div>
        </div>
      </div>
    </section>
  );
}
