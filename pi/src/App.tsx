import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import {
  useGlobalSettings,
  usePluginMessage,
  useSendToPlugin,
  useSettings,
  useStreamDeck
} from "@mikanseilaboratory/streamdeck-pi-client";
import type { LiveCatalog, LiveInput, LiveInstance, VmixConfigBridge } from "./bridge";
import type { Appearance, ActionParams, ActionSettings, GlobalSettings, InstanceConfig, ShortcutCall, TargetGroup, TargetSelector } from "./generated/contracts";
import shortcuts from "./generated/shortcuts.json";

type ShortcutEntry = { Name: string; Description: string; Parameters: string[] | null; Category?: string };
type NetworkInterfaceOption = { id: string; name: string; isUp: boolean; isPhysical: boolean; rxLinkSpeedBps: number; txLinkSpeedBps: number };
const SHORTCUTS = shortcuts as ShortcutEntry[];
const SHORTCUT_CATEGORIES = [...new Set(SHORTCUTS.map((item) => item.Category).filter((item): item is string => Boolean(item)))];

function categoryForShortcutKind(kind: string) {
  if (!kind.startsWith("shortcut-")) return undefined;
  const slug = kind.slice("shortcut-".length);
  return SHORTCUTS.find((item) => (item.Category ?? "").toLowerCase() === slug)?.Category;
}

const emptyParams = (): ActionParams => ({
  tallyPress: "", feedbackKind: "", feedbackInput: "", feedbackMix: 0, feedbackOverlay: 1, sequence: [], feedbackRules: [],
  input: "",
  useInputNumber: false,
  mix: 0,
  effect: "Cut",
  durationMs: "",
  overlay: 1,
  overlayMode: "toggle",
  replayAction: "play",
  channel: "",
  audioTarget: "input",
  bus: "A",
  listAction: "next",
  index: "",
  titleAction: "settext",
  value: "",
  selectedName: "",
  functionName: "",
  extra: "",
  raw: "",
  step: 1,
  rateMode: "rate",
  mixerMode: "bus",
  programMode: "cutDirect",
  commandMode: "",
  activeColor: "",
  release: emptyCall(),
  rawRotateUp: "",
  rawRotateDown: "",
  rawPush: "",
  rawTouch: "",
  rawLongTouch: "",
  networkInterface: "",
  networkIncludeVirtual: false,
  audioStepDb: 1,
  audioFineStepDb: 0.5,
  audioFaderTimeoutMs: 1500,
  audioShowPeakHold: true,
  audioShowClipIndicator: true,
  audioShowStatus: true,
  countdownDuration: 300,
  countdownStep: 30,
  countdownFineStep: 5,
  countdownWarning: 30,
  countdownCritical: 10,
  countdownAdjustRunning: true,
  mediaSeekStep: 5,
  mediaFineStep: 1,
  mediaWarning: 30,
  mediaCritical: 10,
  mediaStartPosition: false,
  mediaRestart: true,
  rawRelease: "",
  fadeInMs: 1000,
  fadeOutMs: 1000,
  targetVolume: 100,
  stopAfterFadeOut: true,
  startBeforeFadeIn: true,
  fadeMode: "playStop"
});

const emptyCall = (): ShortcutCall => ({
  functionName: "",
  input: "",
  value: "",
  channel: "",
  mix: 0,
  durationMs: "",
  selectedName: "",
  extra: ""
});

const appearanceDefaults: Appearance = {
  style: "bar", iconSource: "default", iconSize: 64, iconPosition: "center",
  showInstanceLabel: true, pgmColor: "#e23b3b", pvwColor: "#3cbe6c",
  bothColor: "#a66cff", idleColor: "#2a3140", titleMode: "default", customTitle: ""
};

const actionDefaults: ActionSettings = {
  appearance: appearanceDefaults,
  common: { target: { kind: "all" }, sharedParams: true },
  advanced: { longPress: false, longPressMs: 0 },
  shared: emptyParams(),
  params: {}
};

const localhostInstance = (): InstanceConfig => ({
  id: "localhost",
  name: "Localhost",
  host: "127.0.0.1",
  port: 8099,
  color: "#4c8dff",
  enabled: true,
  xmlIntervalMs: 100
});

const globalDefaults: GlobalSettings = {
  instances: [localhostInstance()],
  groups: [],
  fgColor: "#f4f7fb",
  seeded: false
};

const CONFIG_WINDOW = "vmix-config";
const TRANSITION_BUTTONS = ["Transition1", "Transition2", "Transition3", "Transition4"];
const STINGERS = ["Stinger1", "Stinger2", "Stinger3", "Stinger4", "Stinger5", "Stinger6", "Stinger7", "Stinger8"];
const EFFECTS = ["Cut", "Fade", "Merge", ...TRANSITION_BUTTONS, ...STINGERS];
const DIALS = ["customcountdown", "mediacontrol", "audiocontrol", "networkmonitor", "volume", "replayjog", "gain", "headphones", "mixer", "rate", "replayspeed", "position", "rawdial"];
const DIRECT = new Set([
  "loop",
  "playlist",
  "restart",
  "quickplay",
  "snapshot",
  "go",
  "countdown",
  "browser",
  "script",
  "preset",
  "previewstep",
  "ptz",
  "replaycamera",
  "audioauto",
  "soloalloff",
  "datasource"
]);
const TOGGLES = ["overlay", "fadetoblack", "recording", "streaming", "external", "multicorder", "fullscreen", "replay", "mute", "solo", "bussend", "play", "list", "loop", "playlist"];

export function App() {
  const deck = useStreamDeck();
  const kind = deck.actionInfo?.action.split(".").at(-1) ?? "program";
  const global = useGlobalSettings<GlobalSettings>(globalDefaults);
  const action = useSettings<ActionSettings>(actionDefaults);
  const send = useSendToPlugin();
  const [statuses, setStatuses] = useState<LiveInstance[]>([]);
  const [catalogs, setCatalogs] = useState<LiveCatalog[]>([]);
  const [networkInterfaces, setNetworkInterfaces] = useState<NetworkInterfaceOption[]>([]);
  const settingsRef = useRef(global.settings);
  const statusRef = useRef(statuses);
  const listenersRef = useRef(new Set<(instances: LiveInstance[]) => void>());
  const configWindowRef = useRef<Window | null>(null);
  const sendRef = useRef(send);
  settingsRef.current = global.settings;
  statusRef.current = statuses;
  sendRef.current = send;

  usePluginMessage((payload: { type?: string; instances?: LiveInstance[]; items?: LiveCatalog[] | NetworkInterfaceOption[]; networkInterfaces?: NetworkInterfaceOption[] }) => {
    if (payload.type === "status" && payload.instances) setStatuses(payload.instances);
    if (payload.type === "inputs" && payload.items) setCatalogs(payload.items as LiveCatalog[]);
    if (payload.type === "status" && payload.networkInterfaces) setNetworkInterfaces(payload.networkInterfaces);
    if (payload.type === "networkInterfaces" && payload.items) setNetworkInterfaces(payload.items as NetworkInterfaceOption[]);
  });

  useEffect(() => {
    const bridge: VmixConfigBridge = {
      getSettings: () => settingsRef.current,
      setSettings: (next) => global.setSettings(next),
      reconnect: (id) => {
        const ids = id ? [id] : settingsRef.current.instances.map((instance) => instance.id);
        for (const item of ids) sendRef.current({ type: "reconnect", id: item });
      },
      subscribe: (listener) => {
        listenersRef.current.add(listener);
        listener(statusRef.current);
        return () => listenersRef.current.delete(listener);
      }
    };
    window.vmixConfig = bridge;
    return () => {
      if (window.vmixConfig === bridge) delete window.vmixConfig;
    };
  }, [global.setSettings]);

  useEffect(() => {
    for (const listener of listenersRef.current) listener(statuses);
    const child = configWindowRef.current;
    if (child && !child.closed && child.opener === window) {
      child.refreshVmixConfig?.(settingsRef.current, statuses);
    }
  }, [statuses, global.settings]);

  useEffect(() => {
    send({ type: "ready" });
    const retry = window.setTimeout(() => send({ type: "ready" }), 250);
    return () => window.clearTimeout(retry);
  }, [send]);

  useEffect(() => {
    return deck.subscribe("didReceiveGlobalSettings", (payload) => {
      if (!payload || typeof payload !== "object" || Array.isArray(payload)) return;
      sendRef.current({ type: "globalSettings", settings: payload });
    });
  }, [deck]);

  const instances = global.settings.instances ?? [];
  const groups = global.settings.groups ?? [];
  const target = action.settings.common?.target ?? { kind: "all" as const };
  const hasFields = true;

  const openConfig = () => {
    const features = "width=760,height=840";
    const existing = window.open("", CONFIG_WINDOW);
    if (!existing) return;
    let owned = false;
    try {
      owned = existing.opener === window;
    } catch {
      owned = false;
    }
    if (!owned) {
      existing.close();
      configWindowRef.current = window.open("./configuration.html", CONFIG_WINDOW, features);
      return;
    }
    const href = existing.location.href;
    if (href.includes("configuration.html")) {
      existing.focus();
      existing.refreshVmixConfig?.(settingsRef.current, statusRef.current);
      configWindowRef.current = existing;
      return;
    }
    existing.location.href = new URL("./configuration.html", window.location.href).href;
    configWindowRef.current = existing;
  };

  return (
    <div className="sdpi-wrapper">
      {kind !== "customcountdown" && <>
      <div className="sdpi-heading">Target</div>
      <TargetPicker
        instances={instances}
        groups={groups}
        statuses={statuses}
        value={target}
        onChange={(next) =>
          action.setSettings((previous) => ({
            ...previous,
            common: { ...previous.common, target: next }
          }))
        }
      />
      {hasFields && (
        <CheckRow
          label="Parameters"
          checked={action.settings.common?.sharedParams !== false}
          text="Same values for every target"
          onChange={(checked) =>
            action.setSettings((previous) => ({
              ...previous,
              common: { ...previous.common, sharedParams: checked }
            }))
          }
        />
      )}
      </>}
      {hasFields && (
        <Params
          kind={kind}
          shared={kind === "customcountdown" || action.settings.common?.sharedParams !== false}
          instances={instances}
          target={target}
          groups={groups}
          settings={action.settings}
          setSettings={action.setSettings}
          catalogs={catalogs}
          networkInterfaces={networkInterfaces}
        />
      )}
      {!DIALS.includes(kind) && (
        <AppearanceFields value={{ ...appearanceDefaults, ...action.settings.appearance }}
          onChange={(patch) => action.setSettings((previous) => ({
            ...previous, appearance: { ...appearanceDefaults, ...previous.appearance, ...patch }
          }))} />
      )}
      <div className="sdpi-heading">Connections</div>
      <div className="sdpi-item">
        <div className="sdpi-item-label">vMix</div>
        <button className="sdpi-item-value" type="button" onClick={openConfig}>
          Manage instances
        </button>
      </div>
    </div>
  );
}

function AppearanceFields({ value, onChange }: { value: Appearance; onChange: (patch: Partial<Appearance>) => void }) {
  const colors = [["pgmColor", "Program"], ["pvwColor", "Preview"], ["bothColor", "Both"], ["idleColor", "Idle"]] as const;
  return <>
    <div className="sdpi-heading">Appearance</div>
    <SelectField label="Feedback style" value={value.style} options={["bar", "full", "border"]} labels={["Status bar", "Full background", "Border"]} onChange={(style) => onChange({ style })} />
    <SelectField label="Icon" value={value.iconSource} options={["default", "dynamic", "none"]} labels={["Default", "Dynamic", "None"]} onChange={(iconSource) => onChange({ iconSource })} />
    {value.iconSource !== "none" && <>
      <div className="sdpi-item"><div className="sdpi-item-label">Icon size</div><input className="sdpi-item-value" type="range" min={24} max={96} step={4} value={value.iconSize} onChange={(e) => onChange({ iconSize: Number(e.target.value) })} /><span>{value.iconSize}px</span></div>
      <SelectField label="Icon position" value={value.iconPosition} options={["top", "center", "bottom"]} onChange={(iconPosition) => onChange({ iconPosition })} />
    </>}
    <CheckRow label="Instance label" checked={value.showInstanceLabel} text="Show for multiple targets" onChange={(showInstanceLabel) => onChange({ showInstanceLabel })} />
    {colors.map(([key, label]) => <div className="sdpi-item" key={key}><div className="sdpi-item-label">{label} color</div><input className="sdpi-item-value" type="color" value={value[key]} onChange={(e) => onChange({ [key]: e.target.value })} /><button type="button" onClick={() => onChange({ [key]: appearanceDefaults[key] })}>Reset</button></div>)}
    <SelectField label="Title" value={value.titleMode === "manual" ? "default" : value.titleMode} options={value.titleMode === "custom" ? ["default", "inputName", "none", "custom"] : ["default", "inputName", "none"]} labels={value.titleMode === "custom" ? ["Auto", "Input name", "None", "Legacy custom"] : ["Auto", "Input name", "None"]} onChange={(titleMode) => onChange({ titleMode })} />
    {value.titleMode === "custom" && <p className="shortcut-note">Legacy title: {value.customTitle}. Choose Auto, Input name or None to replace this legacy setting.</p>}
    <button type="button" className="sdpi-item-value" onClick={() => onChange(appearanceDefaults)}>Reset appearance</button>
  </>;
}

function TargetPicker({
  instances,
  groups,
  statuses,
  value,
  onChange
}: {
  instances: InstanceConfig[];
  groups: TargetGroup[];
  statuses: LiveInstance[];
  value: TargetSelector;
  onChange: (value: TargetSelector) => void;
}) {
  const [preferMultiple, setPreferMultiple] = useState(value.kind === "instances" && value.ids.length !== 1);
  useEffect(() => {
    if (value.kind !== "instances") setPreferMultiple(false);
  }, [value]);
  const mode = preferMultiple ? "multiple" : targetMode(value);
  const selected = value.kind === "instances" ? value.ids : [];
  return (
    <>
      <div type="select" className="sdpi-item">
        <div className="sdpi-item-label">Send to</div>
        <select
          className="sdpi-item-value select"
          value={mode}
          onChange={(event) => {
            const next = event.target.value;
            setPreferMultiple(next === "multiple");
            onChange(selectorFromMode(next, selected));
          }}
        >
          <option value="all">All enabled</option>
          {groups.map((group) => (
            <option key={group.id} value={`group:${group.id}`}>
              Group: {group.name || "Untitled"}
            </option>
          ))}
          {instances.map((instance) => (
            <option key={instance.id} value={`instance:${instance.id}`}>
              {instance.name || "vMix"}
              {instance.enabled ? "" : " (disabled)"}
            </option>
          ))}
          <option value="multiple">Multiple instances</option>
        </select>
      </div>
      {mode === "multiple" && (
        <div type="checkbox" className="sdpi-item targets">
          <div className="sdpi-item-label">Instances</div>
          <div className="sdpi-item-value">
            {instances.length === 0 && <span>No instances yet</span>}
            {instances.map((instance) => {
              const id = `target-${instance.id}`;
              const on = selected.includes(instance.id);
              const status = statuses.find((item) => item.id === instance.id)?.status?.kind;
              return (
                <div className="sdpi-item-child" key={instance.id}>
                  <input
                    id={id}
                    type="checkbox"
                    checked={on}
                    onChange={() => {
                      const ids = on ? selected.filter((item) => item !== instance.id) : [...selected, instance.id];
                      onChange({ kind: "instances", ids });
                    }}
                  />
                  <label htmlFor={id}>
                    <span></span>
                    <i className={`swatch status-dot ${status ?? ""}`} style={{ background: statusColor(status, instance.color) }} />
                    {instance.name || "vMix"}
                  </label>
                </div>
              );
            })}
          </div>
        </div>
      )}
    </>
  );
}

function CheckRow({
  label,
  checked,
  text,
  onChange
}: {
  label: string;
  checked: boolean;
  text: string;
  onChange: (checked: boolean) => void;
}) {
  const id = `check-${label.replace(/\s+/g, "-").toLowerCase()}`;
  return (
    <div type="checkbox" className="sdpi-item">
      <div className="sdpi-item-label">{label}</div>
      <input id={id} className="sdpi-item-value" type="checkbox" checked={checked} onChange={(event) => onChange(event.target.checked)} />
      <label htmlFor={id}>
        <span></span>
        {text}
      </label>
    </div>
  );
}

function Params({
  kind,
  shared,
  instances,
  target,
  groups,
  settings,
  setSettings,
  catalogs,
  networkInterfaces
}: {
  kind: string;
  shared: boolean;
  instances: InstanceConfig[];
  target: TargetSelector;
  groups: TargetGroup[];
  settings: ActionSettings;
  setSettings: (next: ActionSettings | ((previous: ActionSettings) => ActionSettings)) => void;
  catalogs: LiveCatalog[];
  networkInterfaces: NetworkInterfaceOption[];
}) {
  const targeted = useMemo(() => instancesForTarget(instances, groups, target), [instances, groups, target]);
  const [selectedId, setSelectedId] = useState(targeted[0]?.id ?? "");
  const activeId = targeted.some((instance) => instance.id === selectedId) ? selectedId : targeted[0]?.id ?? "";
  const editors = shared
    ? [{ id: "shared", name: "Shared", params: settings.shared ?? emptyParams() }]
    : targeted
        .filter((instance) => instance.id === activeId)
        .map((instance) => ({
          id: instance.id,
          name: instance.name,
          params: settings.params?.[instance.id] ?? settings.shared ?? emptyParams()
        }));
  const catalogIds = useMemo(
    () => catalogIdsFor(catalogs, shared ? targeted.map((instance) => instance.id) : [activeId]),
    [catalogs, shared, targeted, activeId]
  );
  const inputOptions = useMemo(() => inputsFor(catalogs, catalogIds), [catalogs, catalogIds]);
  const mixOptions = useMemo(() => mixesFor(catalogs, catalogIds), [catalogs, catalogIds]);
  const dynamic = useMemo(() => dynamicFor(catalogs, catalogIds), [catalogs, catalogIds]);

  const write = (id: string, params: ActionParams) => {
    setSettings((previous) => {
      if (id === "shared") return { ...previous, shared: params };
      return { ...previous, params: { ...previous.params, [id]: params } };
    });
  };

  return (
    <>
      <div className="sdpi-heading">Action</div>
      {!shared && (
        <div type="select" className="sdpi-item">
          <div className="sdpi-item-label">Instance</div>
          <select className="sdpi-item-value select" value={activeId} onChange={(event) => setSelectedId(event.target.value)}>
            {targeted.map((instance) => (
              <option key={instance.id} value={instance.id}>
                {instance.name || "vMix"}
              </option>
            ))}
          </select>
        </div>
      )}
      {editors.map((editor) => (
        <div key={editor.id}>
        <ActionFields
          kind={kind}
          params={{ ...emptyParams(), ...editor.params }}
          inputs={inputOptions}
          mixes={mixOptions}
          dynamic={dynamic}
          networkInterfaces={networkInterfaces}
          onChange={(params) => write(editor.id, params)}
        />
        {!DIALS.includes(kind) && <ExtraKeyFields params={editor.params} inputs={inputOptions} mixes={mixOptions} dynamic={dynamic} onChange={(params) => write(editor.id, params)} />}
        </div>
      ))}
    </>
  );
}

function ExtraKeyFields({params, inputs, mixes, dynamic, onChange}: {params: ActionParams; inputs: LiveInput[]; mixes: number[]; dynamic: string[]; onChange: (params: ActionParams) => void}) {
  const monitor = params.feedbackKind || "";
  const sequence = params.sequence ?? [];
  const emptyPredicate = () => ({kind:"",input:"",mix:0,overlay:1,when:"active"});
  const rules = params.feedbackRules ?? [];
  const move = <T,>(items: T[], i: number, delta: number): T[] => { const next = [...items]; const j = i + delta; if (j >= 0 && j < next.length) [next[i],next[j]] = [next[j],next[i]]; return next; };
  const patchRule = (i: number, patch: Partial<(typeof rules)[number]>) => onChange({...params,feedbackRules:rules.map((rule,j)=>i===j?{...rule,...patch}:rule)});
  const changeStep = (index: number, patch: Partial<(typeof sequence)[number]>) => onChange({...params,sequence:sequence.map((step,i)=>i===index?{...step,...patch}:step)});
  return <>
    <div className="sdpi-heading">Feedback</div>
    <SelectField label="Monitor" value={monitor} options={["","tally","overlay","recording","streaming","external","fadetoblack","play","mute","loop"]} labels={["Follow action","Input Tally","Overlay","Recording","Streaming","External","Fade to Black","Playback","Input Audio","Input Loop"]} onChange={(feedbackKind)=>onChange({...params,feedbackKind})}/>
    {["tally","overlay","play","mute","loop"].includes(monitor) && <InputField params={{...params,input:params.feedbackInput || "",useInputNumber:false}} inputs={inputs} dynamic={dynamic} allowNumber={false} onChange={(next)=>onChange({...params,feedbackInput:next.input})}/>}
    {["tally","overlay"].includes(monitor) && <SelectField label="Monitor Mix" value={String(params.feedbackMix || 0)} options={["0",...mixes.filter(m=>m!==0).map(String)]} onChange={(v)=>onChange({...params,feedbackMix:Number(v)})}/>}
    {monitor==="overlay" && <NumberSelect label="Monitor Overlay" value={params.feedbackOverlay || 1} max={8} onChange={(feedbackOverlay)=>onChange({...params,feedbackOverlay})}/>}
    <div className="sdpi-heading">Feedback priority rules</div>
    <p className="shortcut-note">First matching rule wins; otherwise use the monitor above.</p>
    {rules.map((rule,i)=><div key={i}>
      <SelectField label={`Rule ${i+1}`} value={rule.kind} options={["tally","overlay","recording","streaming","external","fadetoblack","play","mute","loop"]} labels={["Input Tally","Overlay","Recording","Streaming","External","Fade to Black","Playback","Input Audio","Input Loop"]} onChange={(kind)=>patchRule(i,{kind})}/>
      {["tally","overlay","play","mute","loop"].includes(rule.kind) && <InputField params={{...params,input:rule.input,useInputNumber:false}} inputs={inputs} dynamic={dynamic} allowNumber={false} onChange={(next)=>patchRule(i,{input:next.input})}/>}
      {["tally","overlay"].includes(rule.kind) && <SelectField label="Mix" value={String(rule.mix)} options={["0",...mixes.filter(m=>m!==0).map(String)]} onChange={(v)=>patchRule(i,{mix:Number(v)})}/>}
      {rule.kind==="overlay" && <NumberSelect label="Overlay" value={rule.overlay || 1} max={8} onChange={(overlay)=>patchRule(i,{overlay})}/>}
      <SelectField label="When" value={rule.when} options={["active","program","preview","both","inactive","occupied"]} onChange={(when)=>patchRule(i,{when})}/>
      <button type="button" disabled={i===0} onClick={()=>onChange({...params,feedbackRules:move(rules,i,-1)})}>Up</button>
      <button type="button" disabled={i===rules.length-1} onClick={()=>onChange({...params,feedbackRules:move(rules,i,1)})}>Down</button>
      <button type="button" onClick={()=>onChange({...params,feedbackRules:rules.filter((_,j)=>j!==i)})}>Remove rule</button>
    </div>)}
    <button type="button" disabled={rules.length>=32} onClick={()=>onChange({...params,feedbackRules:[...rules,{kind:"tally",input:"",mix:0,overlay:1,when:"active"}]})}>Add rule</button>
    <div className="sdpi-heading">Additional functions</div>
    <p className="shortcut-note">Run after the primary press action, in order. Delay is before each function. Each function waits for its own vMix reply; errors stop that target. Conditions use fresh XML; unknown state stops execution.</p>
    {sequence.map((step,i)=><div key={i}>
      <TextField label="Delay (ms)" value={String(step.delayMs)} onChange={(v)=>changeStep(i,{delayMs:Math.min(60000,Math.max(0,Math.trunc(Number(v)||0)))})}/>
      <ExecutionPredicate label="Before function" rule={step.condition ?? emptyPredicate()} params={params} inputs={inputs} mixes={mixes} dynamic={dynamic} onChange={(condition)=>changeStep(i,{condition})}/>
      {!!step.condition?.kind && <SelectField label="If false" value={step.otherwise || "skip"} options={["skip","abort"]} labels={["Skip this function","Abort sequence"]} onChange={(otherwise)=>changeStep(i,{otherwise})}/>}
      <ShortcutFields label={`Function ${i+1}`} call={step.call} inputs={inputs} mixes={mixes} dynamic={dynamic} onChange={(call)=>changeStep(i,{call})}/>
      <ExecutionPredicate label="Verify after function" rule={step.verify ?? emptyPredicate()} params={params} inputs={inputs} mixes={mixes} dynamic={dynamic} onChange={(verify)=>changeStep(i,{verify})}/>
      <TextField label="Timeout (ms)" value={String(step.timeoutMs || 5000)} onChange={(v)=>changeStep(i,{timeoutMs:Math.min(60000,Math.max(250,Math.trunc(Number(v)||5000)))})}/>
      <button type="button" disabled={i===0} onClick={()=>onChange({...params,sequence:move(sequence,i,-1)})}>Up</button>
      <button type="button" disabled={i===sequence.length-1} onClick={()=>onChange({...params,sequence:move(sequence,i,1)})}>Down</button>
      <button type="button" onClick={()=>onChange({...params,sequence:sequence.filter((_,j)=>j!==i)})}>Remove function</button>
    </div>)}
    <button type="button" disabled={sequence.length>=32} onClick={()=>onChange({...params,sequence:[...sequence,{call:emptyCall(),delayMs:0,condition:emptyPredicate(),otherwise:"skip",verify:emptyPredicate(),timeoutMs:5000}]})}>Add function</button>
  </>;
}

function ExecutionPredicate({label,rule,params,inputs,mixes,dynamic,onChange}: {
  label:string; rule: import("./generated/contracts").FeedbackRule; params:ActionParams; inputs:LiveInput[]; mixes:number[]; dynamic:string[]; onChange:(rule:import("./generated/contracts").FeedbackRule)=>void;
}) {
  const tally = rule.kind === "tally";
  const overlay = rule.kind === "overlay";
  const modes = tally ? ["active","inactive","program","preview","both"] : overlay ? ["active","inactive","program","preview","both","occupied"] : ["active","inactive"];
  return <>
    <SelectField label={label} value={rule.kind} options={["","tally","overlay","recording","streaming","external","fadetoblack","play","mute","loop"]} labels={["None","Input Tally","Overlay","Recording","Streaming","External","Fade to Black","Playback","Input Muted","Input Loop"]} onChange={(kind)=>onChange({...rule,kind,mix:0,when:"active"})}/>
    {["tally","overlay","play","mute","loop"].includes(rule.kind) && <InputField params={{...params,input:rule.input,useInputNumber:false}} inputs={inputs} dynamic={dynamic} allowNumber={false} onChange={(next)=>onChange({...rule,input:next.input})}/>}
    {tally && <SelectField label="Mix" value={String(rule.mix)} options={["0",...mixes.filter(m=>m!==0).map(String)]} onChange={(v)=>onChange({...rule,mix:Number(v)})}/>}
    {overlay && <NumberSelect label="Main Overlay" value={rule.overlay || 1} max={8} onChange={(v)=>onChange({...rule,overlay:v})}/>}
    {rule.kind && <SelectField label="State" value={modes.includes(rule.when)?rule.when:"active"} options={modes} onChange={(when)=>onChange({...rule,when})}/>}
  </>;
}

function ActionFields({
  kind,
  params,
  inputs,
  mixes,
  dynamic,
  networkInterfaces,
  onChange
}: {
  kind: string;
  params: ActionParams;
  inputs: LiveInput[];
  mixes: number[];
  dynamic: string[];
  networkInterfaces: NetworkInterfaceOption[];
  onChange: (params: ActionParams) => void;
}) {
  const release = (
    <ShortcutFields
      label="On release"
      category={categoryForShortcutKind(kind)}
      call={params.release ?? emptyCall()}
      inputs={inputs}
      mixes={mixes}
      dynamic={dynamic}
      onChange={(release) => onChange({ ...params, release })}
    />
  );
  if (kind === "shortcut" || kind.startsWith("shortcut-")) {
    return (
      <>
        <ShortcutFields
          label="Shortcut"
          category={categoryForShortcutKind(kind)}
          call={callFromParams(params)}
          inputs={inputs}
          mixes={mixes}
          dynamic={dynamic}
          onChange={(call) => onChange(applyCall(params, call))}
        />
        {release}
      </>
    );
  }
  if (kind === "audiofade") {
    return <AudioFadeFields params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />;
  }
  if (DIRECT.has(kind)) {
    return (
      <DirectFields
        kind={kind}
        params={params}
        inputs={inputs}
        dynamic={dynamic}
        onChange={onChange}
        release={release}
      />
    );
  }
  if (kind === "replayjog" || kind === "replayspeed") {
    return (
      <>
        <ReplayChannelField params={params} onChange={onChange} />
        {kind === "replayspeed" ? (
          <ReplaySpeedStepField params={params} onChange={onChange} />
        ) : (
          <StepField params={params} onChange={onChange} min={1} max={100} increment={1} />
        )}
        {kind === "replayspeed" && (
          <p className="shortcut-note">Each tick adds or subtracts this step. 0.01 is 1%.</p>
        )}
      </>
    );
  }
  if (kind === "gain") {
    return (
      <>
        <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />
        <StepField params={params} onChange={onChange} min={0.5} max={6} increment={0.5} />
      </>
    );
  }
  if (kind === "headphones") {
    return <StepField params={params} onChange={onChange} min={1} max={100} increment={1} />;
  }
  if (kind === "mixer") {
    return (
      <>
        <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />
        <SelectField label="Mixer" value={params.mixerMode} options={["bus", "channel"]} onChange={(mixerMode) => onChange({ ...params, mixerMode })} />
        {params.mixerMode === "channel" ? (
          <NumberSelect label="Channel" value={Number(params.index) || 1} max={16} onChange={(index) => onChange({ ...params, index: String(index) })} />
        ) : (
          <SelectField label="Bus" value={params.bus} options={["A", "B", "C", "D", "E", "F", "G", "M"]} onChange={(bus) => onChange({ ...params, bus })} />
        )}
        <StepField params={params} onChange={onChange} min={1} max={100} increment={1} />
      </>
    );
  }
  if (kind === "rate") {
    return (
      <>
        <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />
        <SelectField label="Mode" value={params.rateMode} options={["rate", "slow"]} onChange={(rateMode) => onChange({ ...params, rateMode })} />
        <StepField params={params} onChange={onChange} min={0.05} max={1} increment={0.05} />
      </>
    );
  }
  if (kind === "customcountdown") {
    return <>
      <TimeNumber label="Default duration (s)" value={params.countdownDuration} max={359999} onChange={(v) => onChange({...params, countdownDuration: v})} />
      <TimeNumber label="Step (s)" value={params.countdownStep} max={359999} onChange={(v) => onChange({...params, countdownStep: v})} />
      <TimeNumber label="Fine step (s)" value={params.countdownFineStep} max={359999} onChange={(v) => onChange({...params, countdownFineStep: v})} />
      <TimeNumber label="Warning (s)" value={params.countdownWarning} max={359999} onChange={(v) => onChange({...params, countdownWarning: v})} />
      <TimeNumber label="Critical (s)" value={params.countdownCritical} max={359999} onChange={(v) => onChange({...params, countdownCritical: v})} />
      <CheckRow label="Running" checked={params.countdownAdjustRunning} text="Allow time adjustment while running" onChange={(countdownAdjustRunning) => onChange({...params,countdownAdjustRunning})} />
      <p className="shortcut-note">Local timer. Push starts or pauses; touch resets; long touch restores default duration.</p>
    </>;
  }
  if (kind === "mediacontrol") {
    return <>
      <p className="shortcut-note">Select exactly one enabled vMix instance and a timed media input.</p>
      <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />
      <SelectField label="Default display" value={params.mediaStartPosition ? "position" : "remain"} options={["remain","position"]} onChange={(v) => onChange({...params,mediaStartPosition:v==="position"})} />
      <TimeNumber label="Seek step (s)" value={params.mediaSeekStep} max={3600} onChange={(v) => onChange({...params, mediaSeekStep: v})} />
      <TimeNumber label="Fine seek (s)" value={params.mediaFineStep} max={3600} onChange={(v) => onChange({...params, mediaFineStep: v})} />
      <TimeNumber label="Warning (s)" value={params.mediaWarning} max={359999} onChange={(v) => onChange({...params, mediaWarning: v})} />
      <TimeNumber label="Critical (s)" value={params.mediaCritical} max={359999} onChange={(v) => onChange({...params, mediaCritical: v})} />
      <CheckRow label="Restart" checked={params.mediaRestart} text="Enable long-touch restart" onChange={(mediaRestart) => onChange({...params,mediaRestart})} />
      <p className="shortcut-note">Push toggles Remain / Position; touch plays or pauses. Hold and rotate for fine seek.</p>
    </>;
  }
  if (kind === "position") {
    return (
      <>
        <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />
        <StepField params={params} onChange={onChange} min={100} max={10000} increment={100} />
      </>
    );
  }
  if (kind === "rawdial") {
    return (
      <>
        <TextField label="Rotate right" value={params.rawRotateUp} onChange={(rawRotateUp) => onChange({ ...params, rawRotateUp })} />
        <TextField label="Rotate left" value={params.rawRotateDown} onChange={(rawRotateDown) => onChange({ ...params, rawRotateDown })} />
        <TextField label="Push" value={params.rawPush} onChange={(rawPush) => onChange({ ...params, rawPush })} />
        <TextField label="Touch" value={params.rawTouch} onChange={(rawTouch) => onChange({ ...params, rawTouch })} />
        <TextField label="Long Touch" value={params.rawLongTouch} onChange={(rawLongTouch) => onChange({ ...params, rawLongTouch })} />
        <p className="shortcut-note">Type Play&amp;Input=1. The FUNCTION word is added when sending. An empty field sends nothing.</p>
      </>
    );
  }
  if (kind === "raw") {
    return (
      <>
        <TextField label="Function" value={params.raw} onChange={(raw) => onChange({ ...params, raw })} />
        <TextField label="On release" value={params.rawRelease} onChange={(rawRelease) => onChange({ ...params, rawRelease })} />
        <p className="shortcut-note">Type Play&amp;Input=1. The FUNCTION word is added when sending. An empty On release sends nothing.</p>
      </>
    );
  }
  return (
    <>
      {(kind === "program" || kind === "preview" || kind === "tally" || kind === "play" || kind === "transition" || kind === "overlay" || kind === "list" || kind === "title") &&
        showsInput(kind, params) && <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />}
      {(kind === "program" || kind === "preview" || kind === "tally" || kind === "transition" || kind === "overlay") && showsMix(kind, params) && (
        <MixField
          value={params.mix}
          mixes={mixes}
          onChange={(mix) =>
            onChange({
              ...params,
              mix,
              programMode: kind === "program" && mix !== 0 && (params.programMode === "cutDirect" || !params.programMode) ? "cut" : params.programMode
            })
          }
        />
      )}
      {kind === "program" && (
        <SelectField
          label="Switch"
          value={params.mix === 0 ? params.programMode || "cutDirect" : params.programMode === "activeInput" ? "activeInput" : "cut"}
          options={params.mix === 0 ? ["cutDirect", "cut", "activeInput"] : ["cut", "activeInput"]}
          labels={params.mix === 0 ? ["CutDirect", "Cut", "ActiveInput"] : ["Cut", "ActiveInput"]}
          onChange={(programMode) => onChange({ ...params, programMode })}
        />
      )}
      {kind === "tally" && <>
        <SelectField label="On press" value={params.tallyPress || "preview"} options={["preview","program","none"]} labels={["Preview","Program (Cut)","Feedback only"]} onChange={(tallyPress) => onChange({...params,tallyPress})} />
        <p className="shortcut-note">Red = Program, green = Preview, purple = both.</p>
      </>}
      {kind === "transition" && (
        <>
          <TextField label="Effect" value={params.effect} listId="transition-effects" options={EFFECTS} onChange={(effect) => onChange({ ...params, effect })} />
          {!hidesDuration(params.effect) && (
            <TextField label="Duration" value={params.durationMs} onChange={(durationMs) => onChange({ ...params, durationMs })} />
          )}
        </>
      )}
      {kind === "overlay" && (
        <>
          <SelectField
            label="Function"
            value={params.overlayMode || "toggle"}
            options={["toggle", "in", "out", "off", "zoom", "last", "preview", "alloff"]}
            labels={["Toggle on Program", "Transition In", "Transition Out", "Off (Cut)", "Zoom", "Toggle Last Input", "Preview", "All Off"]}
            onChange={(overlayMode) => onChange({ ...params, overlayMode })}
          />
          {params.overlayMode !== "alloff" && <NumberSelect label="Overlay" value={params.overlay} max={8} onChange={(overlay) => onChange({ ...params, overlay })} />}
          {params.overlayMode === "alloff" ? <p className="shortcut-note">Immediately clear all overlays. No Input, channel or Mix parameter.</p> :
            <p className="shortcut-note">Red: selected input on Program. Amber: another input occupies the channel. Preview feedback uses XML; auxiliary Mix occupancy is not available.</p>}
        </>
      )}
      {kind === "replay" && (
        <>
          <SelectField
            label="Action"
            value={params.replayAction}
            options={["play", "pause", "markin", "markout", "markinout", "channel", "startstop", "next", "previous"]}
            labels={["Play", "Pause", "Mark In", "Mark Out", "Mark In/Out", "Channel", "Start/Stop Recording", "Select Next", "Select Previous"]}
            onChange={(replayAction) => onChange({ ...params, replayAction })}
          />
          {params.replayAction !== "startstop" && (
            <ReplayChannelField params={params} onChange={onChange} />
          )}
        </>
      )}
      {(kind === "mute" || kind === "solo" || kind === "bussend" || kind === "volume" || kind === "audiocontrol") && (
        <AudioFields kind={kind} params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />
      )}
      {kind === "audiocontrol" && <>
        <div className="sdpi-heading">Display Settings</div>
        <TextField label="Volume Step (dB)" value={String(params.audioStepDb)} onChange={(v) => onChange({ ...params, audioStepDb: Math.max(0.1, Math.min(6, Number(v) || 1)) })} />
        <TextField label="Fine Step (dB)" value={String(params.audioFineStepDb)} onChange={(v) => onChange({ ...params, audioFineStepDb: Math.max(0.1, Math.min(3, Number(v) || 0.5)) })} />
        <TextField label="Fader Timeout (ms)" value={String(params.audioFaderTimeoutMs)} onChange={(v) => onChange({ ...params, audioFaderTimeoutMs: Math.max(250, Math.min(10000, Math.trunc(Number(v) || 1500))) })} />
        <CheckRow label="Peak Hold" checked={params.audioShowPeakHold} text="Show peak marker" onChange={(audioShowPeakHold) => onChange({ ...params, audioShowPeakHold })} />
        <CheckRow label="Clip Indicator" checked={params.audioShowClipIndicator} text="Show clip warning" onChange={(audioShowClipIndicator) => onChange({ ...params, audioShowClipIndicator })} />
        <CheckRow label="Status" checked={params.audioShowStatus} text="Show MUTE / SOLO / CLIP / GAIN" onChange={(audioShowStatus) => onChange({ ...params, audioShowStatus })} />
      </>}
      {kind === "networkmonitor" && <>
        <div className="sdpi-heading">Network Interface</div>
        <CheckRow label="Adapters" checked={params.networkIncludeVirtual} text="Include logical / virtual adapters" onChange={(networkIncludeVirtual) => onChange({ ...params, networkIncludeVirtual, networkInterface: !networkIncludeVirtual && networkInterfaces.some((item) => item.id === params.networkInterface && !item.isPhysical) ? "" : params.networkInterface })} />
        <SelectField label="Interface" value={params.networkInterface} options={["", ...networkInterfaces.filter((item) => params.networkIncludeVirtual || item.isPhysical).map((item) => item.id)]} labels={["Automatic (first active)", ...networkInterfaces.filter((item) => params.networkIncludeVirtual || item.isPhysical).map((item) => `${item.name} · ${item.isPhysical ? "Physical" : "Virtual"} · ${item.isUp ? "Up" : "Down"}`)]} onChange={(networkInterface) => onChange({ ...params, networkInterface })} />
      </>}
      {kind === "list" && (
        <>
          <SelectField label="Action" value={params.listAction} options={["next", "previous", "select"]} onChange={(listAction) => onChange({ ...params, listAction })} />
          {params.listAction === "select" && <TextField label="Index" value={params.index} onChange={(index) => onChange({ ...params, index })} />}
        </>
      )}
      {kind === "title" && <TitleFields params={params} onChange={onChange} />}
      {TOGGLES.includes(kind) && (
        <ColorField label="Active color" value={params.activeColor} onChange={(activeColor) => onChange({ ...params, activeColor })} />
      )}
      {!DIALS.includes(kind) && release}
    </>
  );
}

function AudioFadeFields({
  params,
  inputs,
  dynamic,
  onChange
}: {
  params: ActionParams;
  inputs: LiveInput[];
  dynamic: string[];
  onChange: (params: ActionParams) => void;
}) {
  return (
    <>
      <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />
      <NumberField label="Fade In (ms)" value={params.fadeInMs} min={0} max={60000} step={100} onChange={(fadeInMs) => onChange({ ...params, fadeInMs })} />
      <NumberField label="Fade Out (ms)" value={params.fadeOutMs} min={0} max={60000} step={100} onChange={(fadeOutMs) => onChange({ ...params, fadeOutMs })} />
      <NumberField label="Target (%)" value={params.targetVolume} min={0} max={100} step={1} onChange={(targetVolume) => onChange({ ...params, targetVolume })} />
      <SelectField
        label="Mode"
        value={params.fadeMode}
        options={["playStop", "playRestart", "loopStop"]}
        labels={["Play / Stop", "Play / Restart", "Loop / Stop"]}
        onChange={(fadeMode) => onChange({ ...params, fadeMode })}
      />
      <CheckRow
        label="Start"
        checked={params.startBeforeFadeIn}
        text="Play before Fade In"
        onChange={(startBeforeFadeIn) => onChange({ ...params, startBeforeFadeIn })}
      />
      <CheckRow
        label="Stop"
        checked={params.stopAfterFadeOut}
        text="Pause after Fade Out"
        onChange={(stopAfterFadeOut) => onChange({ ...params, stopAfterFadeOut })}
      />
      <p className="shortcut-note">
        Press while playing to fade out, and while stopped to fade in. Presses during a fade are ignored. Fade durations and the target are set per instance when targeting several.
      </p>
    </>
  );
}

function NumberField({
  label,
  value,
  min,
  max,
  step,
  onChange
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  onChange: (value: number) => void;
}) {
  return (
    <div className="sdpi-item">
      <div className="sdpi-item-label">{label}</div>
      <input
        className="sdpi-item-value"
        type="number"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(event) => {
          const next = Number(event.target.value);
          onChange(Number.isFinite(next) ? Math.min(max, Math.max(min, Math.round(next))) : min);
        }}
      />
    </div>
  );
}

function hidesDuration(effect: string) {
  const name = effect.trim();
  return TRANSITION_BUTTONS.includes(name) || STINGERS.includes(name);
}

function DirectFields({
  kind,
  params,
  inputs,
  dynamic,
  onChange,
  release
}: {
  kind: string;
  params: ActionParams;
  inputs: LiveInput[];
  dynamic: string[];
  onChange: (params: ActionParams) => void;
  release: ReactNode;
}) {
  const mode = (fallback: string) => params.commandMode || fallback;
  const setMode = (commandMode: string) => onChange({ ...params, commandMode });
  const input = <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />;
  const color = TOGGLES.includes(kind) ? (
    <ColorField label="Active color" value={params.activeColor} onChange={(activeColor) => onChange({ ...params, activeColor })} />
  ) : null;
  if (kind === "loop" || kind === "audioauto") {
    return (
      <>
        {input}
        <SelectField label="Mode" value={mode("toggle")} options={["toggle", "on", "off"]} labels={["Toggle", "On", "Off"]} onChange={setMode} />
        {color}
        {release}
      </>
    );
  }
  if (kind === "playlist") {
    return (
      <>
        <SelectField
          label="Action"
          value={mode("start")}
          options={["start", "stop", "next", "previous"]}
          labels={["Start", "Stop", "Next", "Previous"]}
          onChange={setMode}
        />
        {color}
        {release}
      </>
    );
  }
  if (kind === "restart" || kind === "quickplay" || kind === "go") {
    return (
      <>
        {input}
        {release}
      </>
    );
  }
  if (kind === "snapshot") {
    return (
      <>
        <SelectField label="Source" value={mode("output")} options={["output", "input"]} labels={["Output", "Input"]} onChange={setMode} />
        {params.commandMode === "input" && input}
        <TextField label="Filename" value={params.value} onChange={(value) => onChange({ ...params, value })} />
        {release}
      </>
    );
  }
  if (kind === "countdown") {
    return (
      <>
        {input}
        <SelectField
          label="Action"
          value={mode("start")}
          options={["start", "stop", "pause", "suspend"]}
          labels={["Start", "Stop", "Pause", "Suspend"]}
          onChange={setMode}
        />
        <TextField label="Selected name" value={params.selectedName} onChange={(selectedName) => onChange({ ...params, selectedName })} />
        {release}
      </>
    );
  }
  if (kind === "browser") {
    return (
      <>
        {input}
        <SelectField
          label="Action"
          value={mode("reload")}
          options={["reload", "back", "forward", "navigate"]}
          labels={["Reload", "Back", "Forward", "Navigate"]}
          onChange={setMode}
        />
        {params.commandMode === "navigate" && <TextField label="URL" value={params.value} onChange={(value) => onChange({ ...params, value })} />}
        {release}
      </>
    );
  }
  if (kind === "script") {
    return (
      <>
        <SelectField label="Action" value={mode("start")} options={["start", "stop", "stopall"]} labels={["Start", "Stop", "Stop all"]} onChange={setMode} />
        {params.commandMode !== "stopall" && <TextField label="Script" value={params.value} onChange={(value) => onChange({ ...params, value })} />}
        {release}
      </>
    );
  }
  if (kind === "preset") {
    return (
      <>
        <SelectField label="Action" value={mode("last")} options={["last", "open", "save"]} labels={["Last", "Open", "Save"]} onChange={setMode} />
        {params.commandMode !== "" && params.commandMode !== "last" && (
          <TextField label="Filename" value={params.value} onChange={(value) => onChange({ ...params, value })} />
        )}
        {release}
      </>
    );
  }
  if (kind === "previewstep") {
    return (
      <>
        <SelectField label="Direction" value={mode("next")} options={["next", "previous"]} labels={["Next", "Previous"]} onChange={setMode} />
        {release}
      </>
    );
  }
  if (kind === "ptz") {
    return (
      <>
        {input}
        <SelectField
          label="Move"
          value={mode("home")}
          options={["home", "up", "down", "left", "right", "stop", "zoomin", "zoomout", "zoomstop", "focus"]}
          labels={["Home", "Up", "Down", "Left", "Right", "Stop", "Zoom in", "Zoom out", "Zoom stop", "Focus auto"]}
          onChange={setMode}
        />
        {release}
      </>
    );
  }
  if (kind === "replaycamera") {
    return (
      <>
        <SelectField label="Channel" value={params.channel || "selected"} options={["selected", "a", "b", "c", "d"]} labels={["Selected", "A", "B", "C", "D"]} onChange={(channel) => onChange({ ...params, channel: channel === "selected" ? "" : channel })} />
        <NumberSelect label="Camera" value={Number(params.index) || 1} max={8} onChange={(index) => onChange({ ...params, index: String(index) })} />
        {release}
      </>
    );
  }
  if (kind === "datasource") {
    return (
      <>
        <SelectField
          label="Action"
          value={mode("next")}
          options={["next", "previous", "playpause"]}
          labels={["Next row", "Previous row", "Play / Pause"]}
          onChange={setMode}
        />
        <TextField label="Name" value={params.value} onChange={(value) => onChange({ ...params, value })} />
        {release}
      </>
    );
  }
  return <>{release}</>;
}

function showsInput(kind: string, params: ActionParams) {
  if (kind === "transition") return !TRANSITION_BUTTONS.includes(params.effect.trim());
  if (kind === "overlay") return params.overlayMode === "toggle" || params.overlayMode === "in" || params.overlayMode === "preview" || params.overlayMode === "";
  return true;
}

function showsMix(kind: string, params: ActionParams) {
  if (kind === "transition") return !TRANSITION_BUTTONS.includes(params.effect.trim());
  if (kind === "overlay") return params.overlayMode === "toggle" || params.overlayMode === "in" || params.overlayMode === "last" || params.overlayMode === "";
  return true;
}

function AudioFields({
  kind,
  params,
  inputs,
  dynamic,
  onChange
}: {
  kind: string;
  params: ActionParams;
  inputs: LiveInput[];
  dynamic: string[];
  onChange: (params: ActionParams) => void;
}) {
  const buses = kind === "bussend" ? ["A", "B", "C", "D", "E", "F", "G", "M"] : ["A", "B", "C", "D", "E", "F", "G"];
  return (
    <>
      {kind !== "bussend" && (
        <SelectField
          label="Target"
          value={params.audioTarget}
          options={["input", "master", "bus"]}
          onChange={(audioTarget) => onChange({ ...params, audioTarget })}
        />
      )}
      {(kind === "bussend" || params.audioTarget === "input" || params.audioTarget === "") && (
        <InputField params={params} inputs={inputs} dynamic={dynamic} onChange={onChange} />
      )}
      {(kind === "bussend" || params.audioTarget === "bus") && (
        <SelectField label="Bus" value={params.bus} options={buses} onChange={(bus) => onChange({ ...params, bus })} />
      )}
      {kind === "volume" && <StepField params={params} onChange={onChange} min={1} max={100} increment={1} />}
    </>
  );
}

function TitleFields({ params, onChange }: { params: ActionParams; onChange: (params: ActionParams) => void }) {
  return (
    <>
      <SelectField
        label="Action"
        value={params.titleAction}
        options={["settext", "visible", "setimage"]}
        onChange={(titleAction) => onChange({ ...params, titleAction })}
      />
      {params.titleAction !== "visible" && <TextField label="Value" value={params.value} onChange={(value) => onChange({ ...params, value })} />}
      <TextField label="Selected name" value={params.selectedName} onChange={(selectedName) => onChange({ ...params, selectedName })} />
    </>
  );
}

function ShortcutFields({
  label,
  category,
  call,
  inputs,
  mixes,
  dynamic,
  onChange
}: {
  label: string;
  category?: string;
  call: ShortcutCall;
  inputs: LiveInput[];
  mixes: number[];
  dynamic: string[];
  onChange: (call: ShortcutCall) => void;
}) {
  const migrated = migrateShortcutCall(call);
  useEffect(() => {
    if (migrated) onChange(migrated);
  }, [migrated, onChange]);
  const current = migrated ?? call;
  const derived = SHORTCUTS.find((item) => item.Name === current.functionName)?.Category ?? "";
  const [chosen, setChosen] = useState("");
  const activeCategory = category || derived || chosen;
  const entries = activeCategory ? SHORTCUTS.filter((item) => item.Category === activeCategory) : [];
  const selected = entries.find((item) => item.Name === current.functionName);
  const parameters = selected?.Parameters ?? [];
  const missing = parameters.filter((name) => shortcutParamEmpty(name, current));
  const note = formatShortcutNote(selected?.Description ?? "");
  const chooseCategory = (next: string) => {
    setChosen(next);
    if (next !== derived) onChange(emptyCall());
  };
  return (
    <>
      {!category && (
        <div type="select" className="sdpi-item">
          <div className="sdpi-item-label">{label}</div>
          <select className="sdpi-item-value select" value={activeCategory} onChange={(event) => chooseCategory(event.target.value)}>
            <option value="">None</option>
            {SHORTCUT_CATEGORIES.map((item) => (
              <option key={item} value={item}>
                {item}
              </option>
            ))}
          </select>
        </div>
      )}
      {(category || activeCategory) && (
        <div type="select" className="sdpi-item">
          <div className="sdpi-item-label">{category ? label : "Function"}</div>
          <select
            className="sdpi-item-value select"
            value={entries.some((item) => item.Name === current.functionName) ? current.functionName : ""}
            onChange={(event) => {
              const functionName = event.target.value;
              if (!functionName) setChosen(activeCategory);
              onChange({ ...emptyCall(), functionName });
            }}
          >
            <option value="">None</option>
            {entries.map((item) => (
              <option key={item.Name} value={item.Name}>
                {item.Name}
              </option>
            ))}
          </select>
        </div>
      )}
      {note && <p className="shortcut-note">{note}</p>}
      {parameters.map((name) => (
        <ShortcutParam
          key={name}
          name={name}
          call={current}
          inputs={inputs}
          mixes={mixes}
          dynamic={dynamic}
          onChange={onChange}
        />
      ))}
      {current.functionName && missing.length > 0 && (
        <p className="shortcut-note">{`Missing: ${missing.join(", ")}`}</p>
      )}
    </>
  );
}

function ShortcutParam({
  name,
  call,
  inputs,
  mixes,
  dynamic,
  onChange
}: {
  name: string;
  call: ShortcutCall;
  inputs: LiveInput[];
  mixes: number[];
  dynamic: string[];
  onChange: (call: ShortcutCall) => void;
}) {
  if (name === "Input") {
    return (
      <InputField
        params={callAsParams(call)}
        inputs={inputs}
        dynamic={dynamic}
        allowNumber={false}
        onChange={(params) => onChange({ ...call, input: params.input })}
      />
    );
  }
  if (name === "Mix") {
    return <MixField value={call.mix} mixes={mixes} onChange={(mix) => onChange({ ...call, mix })} />;
  }
  if (name === "Duration") {
    return <TextField label="Duration" value={call.durationMs} onChange={(durationMs) => onChange({ ...call, durationMs })} />;
  }
  if (name === "Value") {
    return <TextField label="Value" value={call.value} onChange={(value) => onChange({ ...call, value })} />;
  }
  if (name === "Channel") {
    const category = SHORTCUTS.find((item) => item.Name === call.functionName)?.Category;
    if (category === "Replay") {
      const stored = call.channel.trim().toUpperCase();
      const options = ["", "A", "B", "C", "D"];
      const labels = ["None", "A", "B", "C", "D"];
      if (stored && !options.includes(stored)) {
        options.push(stored);
        labels.push(stored);
      }
      return (
        <SelectField
          label="Channel"
          value={options.includes(stored) ? stored : ""}
          options={options}
          labels={labels}
          onChange={(channel) => onChange({ ...call, channel })}
        />
      );
    }
    return <TextField label="Channel" value={call.channel} onChange={(channel) => onChange({ ...call, channel })} />;
  }
  if (name === "SelectedName") {
    return <TextField label="Selected name" value={call.selectedName} onChange={(selectedName) => onChange({ ...call, selectedName })} />;
  }
  const extra = extraMap(call.extra);
  return (
    <TextField
      label={name}
      value={extra[name] ?? ""}
      onChange={(value) => onChange({ ...call, extra: writeExtra({ ...extra, [name]: value }) })}
    />
  );
}

function callAsParams(call: ShortcutCall): ActionParams {
  return { ...emptyParams(), input: call.input };
}

function callFromParams(params: ActionParams): ShortcutCall {
  return {
    functionName: params.functionName,
    input: params.input,
    value: params.value,
    channel: params.channel,
    mix: params.mix,
    durationMs: params.durationMs,
    selectedName: params.selectedName,
    extra: params.extra
  };
}

function applyCall(params: ActionParams, call: ShortcutCall): ActionParams {
  return {
    ...params,
    functionName: call.functionName,
    input: call.input,
    value: call.value,
    channel: call.channel,
    mix: call.mix,
    durationMs: call.durationMs,
    selectedName: call.selectedName,
    extra: call.extra
  };
}

function shortcutParamEmpty(name: string, call: ShortcutCall) {
  if (name === "Input") return call.input.trim() === "";
  if (name === "Mix") return false;
  if (name === "Duration") return call.durationMs.trim() === "";
  if (name === "Value") return call.value.trim() === "";
  if (name === "Channel") return call.channel.trim() === "";
  if (name === "SelectedName") return call.selectedName.trim() === "";
  return (extraMap(call.extra)[name] ?? "").trim() === "";
}

function formatShortcutNote(description: string) {
  return description
    .split(/ {2,}/)
    .map((part) => part.trim())
    .filter(Boolean)
    .join("\n");
}

function extraMap(extra: string) {
  const map: Record<string, string> = {};
  for (const piece of extra.split("&")) {
    if (!piece) continue;
    const index = piece.indexOf("=");
    if (index < 0) continue;
    const key = decodeURIComponent(piece.slice(0, index));
    map[key] = decodeURIComponent(piece.slice(index + 1));
  }
  return map;
}

function writeExtra(map: Record<string, string>) {
  return Object.entries(map)
    .filter(([, value]) => value !== "")
    .map(([key, value]) => `${encodeURIComponent(key)}=${encodeURIComponent(value)}`)
    .join("&");
}

function migrateShortcutCall(call: ShortcutCall): ShortcutCall | null {
  const line = call.functionName.trim();
  if (!shortcutLineIsComplete(line)) return null;
  const body = line.includes("://") ? line.slice(line.indexOf("?") + 1) : line.replace(/^function\s+/i, "");
  const next = emptyCall();
  for (const piece of body.split("&")) {
    const index = piece.indexOf("=");
    if (index < 0) {
      if (!next.functionName) next.functionName = decodeURIComponent(piece.trim());
      continue;
    }
    const key = piece.slice(0, index).trim();
    const value = decodeURIComponent(piece.slice(index + 1).trim());
    if (key.toLowerCase() === "function") next.functionName = value;
    else if (key.toLowerCase() === "input") next.input = value;
    else if (key.toLowerCase() === "value") next.value = value;
    else if (key.toLowerCase() === "channel") next.channel = value;
    else if (key.toLowerCase() === "duration") next.durationMs = value;
    else if (key.toLowerCase() === "selectedname") next.selectedName = value;
    else if (key.toLowerCase() === "mix") {
      const tcp = Number(value);
      next.mix = Number.isFinite(tcp) ? tcp + 1 : 0;
    } else {
      const extra = extraMap(next.extra);
      extra[key] = value;
      next.extra = writeExtra(extra);
    }
  }
  return next.functionName ? next : null;
}

function shortcutLineIsComplete(value: string) {
  const lower = value.toLowerCase();
  return (
    lower.startsWith("http://") ||
    lower.startsWith("https://") ||
    lower.startsWith("function=") ||
    lower.startsWith("function ") ||
    value.includes("&") ||
    value.includes("?")
  );
}

function InputField({
  params,
  inputs,
  dynamic = [],
  allowNumber = true,
  onChange
}: {
  params: ActionParams;
  inputs: LiveInput[];
  dynamic?: string[];
  allowNumber?: boolean;
  onChange: (params: ActionParams) => void;
}) {
  const useNumber = params.useInputNumber === true;
  const current = params.input.trim();
  const paramsRef = useRef(params);
  paramsRef.current = params;
  useEffect(() => {
    const migrated = legacySpecialInput(current);
    if (migrated !== current) {
      onChange({ ...paramsRef.current, input: migrated });
      return;
    }
    if (isSpecialInput(current)) return;
    const match = inputs.find((input) => input.key === current || String(input.number) === current);
    if (!match) return;
    const next = inputToken(match, useNumber);
    if (next === current) return;
    onChange({ ...paramsRef.current, input: next });
  }, [inputs, current, useNumber, onChange]);
  const known = isSpecialInput(current) || inputs.some(
    (input) => inputToken(input, useNumber) === current || input.key === current || String(input.number) === current
  );
  const specials = [
    { value: "0", label: "Preview" },
    { value: "-1", label: "Program" },
    ...[1, 2, 3, 4].map((slot) => ({
      value: `Dynamic${slot}`,
      label: dynamicLabel(slot, dynamic[slot - 1] ?? "", inputs)
    }))
  ];
  return (
    <>
      <div type="select" className="sdpi-item">
        <div className="sdpi-item-label">Input</div>
        <select className="sdpi-item-value select" value={current} onChange={(event) => onChange({ ...params, input: event.target.value })}>
          <option value="">None</option>
          {specials.map((item) => (
            <option key={item.value} value={item.value}>
              {item.label}
            </option>
          ))}
          {current !== "" && !known && <option value={current}>{current}</option>}
          {inputs.map((input) => (
            <option key={`${input.number}-${input.key}`} value={inputToken(input, useNumber)}>
              {inputLabel(input)}
            </option>
          ))}
        </select>
      </div>
      {allowNumber && <CheckRow
        label="Number"
        checked={useNumber}
        text="Use number instead"
        onChange={(checked) => {
          const match = inputs.find((input) => input.key === current || String(input.number) === current);
          onChange({
            ...params,
            useInputNumber: checked,
            input: match ? inputToken(match, checked) : current
          });
        }}
      />}
    </>
  );
}

function isSpecialInput(value: string) {
  const token = value.trim().toLowerCase();
  return token === "0" || token === "-1" || token === "preview" || token === "active" || token === "program" || /^dynamic[1-4]$/.test(token);
}

function legacySpecialInput(value: string) {
  const token = value.trim().toLowerCase();
  if (token === "preview") return "0";
  if (token === "active" || token === "program") return "-1";
  return value;
}

function dynamicLabel(slot: number, raw: string, inputs: LiveInput[]) {
  const token = raw.trim();
  if (!token) return `Dynamic ${slot}`;
  const match = inputs.find((input) => String(input.number) === token || input.key === token || input.title === token);
  return match ? `Dynamic ${slot}: ${inputLabel(match)}` : `Dynamic ${slot}: ${token}`;
}

function inputToken(input: LiveInput, useNumber: boolean) {
  if (useNumber || !input.key) return String(input.number);
  return input.key;
}

function MixField({ value, mixes, onChange }: { value: number; mixes: number[]; onChange: (mix: number) => void }) {
  const current = value === 1 ? 0 : value;
  const options = mixes.includes(current) ? mixes : [...mixes, current].sort((left, right) => left - right);
  return (
    <div type="select" className="sdpi-item">
      <div className="sdpi-item-label">Mix</div>
      <select className="sdpi-item-value select" value={String(current)} onChange={(event) => onChange(Number(event.target.value))}>
        {options.map((mix) => (
          <option key={mix} value={mix}>
            {mix === 0 ? "Main" : `Mix ${mix}`}
          </option>
        ))}
      </select>
    </div>
  );
}

function TimeNumber({label,value,max,onChange}: {label:string;value:number;max:number;onChange:(v:number)=>void}) {
  return <div className="sdpi-item"><div className="sdpi-item-label">{label}</div><input className="sdpi-item-value" type="number" min={1} max={max} step={1} value={value} onChange={(e)=>onChange(Math.max(1,Math.min(max,Math.trunc(Number(e.target.value)||1))))}/></div>;
}

function StepField({
  params,
  onChange,
  min,
  max,
  increment
}: {
  params: ActionParams;
  onChange: (params: ActionParams) => void;
  min: number;
  max: number;
  increment: number;
}) {
  return (
    <div className="sdpi-item">
      <div className="sdpi-item-label">Step</div>
      <input
        className="sdpi-item-value"
        type="number"
        min={min}
        max={max}
        step={increment}
        value={params.step}
        onChange={(event) => onChange({ ...params, step: Number(event.target.value) })}
      />
    </div>
  );
}

function NumberSelect({ label, value, max, onChange }: { label: string; value: number; max: number; onChange: (value: number) => void }) {
  const current = Math.min(max, Math.max(1, value || 1));
  return (
    <div type="select" className="sdpi-item">
      <div className="sdpi-item-label">{label}</div>
      <select className="sdpi-item-value select" value={String(current)} onChange={(event) => onChange(Number(event.target.value))}>
        {Array.from({ length: max }, (_, index) => index + 1).map((item) => (
          <option key={item} value={item}>
            {item}
          </option>
        ))}
      </select>
    </div>
  );
}

function SelectField({
  label,
  value,
  options,
  labels,
  onChange
}: {
  label: string;
  value: string;
  options: string[];
  labels?: string[];
  onChange: (value: string) => void;
}) {
  return (
    <div type="select" className="sdpi-item">
      <div className="sdpi-item-label">{label}</div>
      <select className="sdpi-item-value select" value={value} onChange={(event) => onChange(event.target.value)}>
        {options.map((option, index) => (
          <option key={option} value={option}>
            {labels?.[index] ?? option}
          </option>
        ))}
      </select>
    </div>
  );
}

function ReplaySpeedStepField({ params, onChange }: { params: ActionParams; onChange: (params: ActionParams) => void }) {
  const paramsRef = useRef(params);
  const onChangeRef = useRef(onChange);
  paramsRef.current = params;
  onChangeRef.current = onChange;
  useEffect(() => {
    if (Math.abs(params.step - 1) > 1e-6) return;
    onChangeRef.current({ ...paramsRef.current, step: 0.01 });
  }, [params.step]);
  return <StepField params={params} onChange={onChange} min={0.01} max={0.1} increment={0.01} />;
}

function ReplayChannelField({ params, onChange }: { params: ActionParams; onChange: (params: ActionParams) => void }) {
  const paramsRef = useRef(params);
  const onChangeRef = useRef(onChange);
  paramsRef.current = params;
  onChangeRef.current = onChange;
  useEffect(() => {
    if (params.channel.trim()) return;
    onChangeRef.current({ ...paramsRef.current, channel: "a" });
  }, [params.channel]);
  const letter = params.channel.trim().toLowerCase();
  const shown = letter === "b" || letter === "c" || letter === "d" ? letter : "a";
  return <SelectField label="Channel" value={shown} options={["a", "b", "c", "d"]} labels={["A", "B", "C", "D"]} onChange={(channel) => onChange({ ...params, channel })} />;
}

function ColorField({ label, value, onChange }: { label: string; value: string; onChange: (value: string) => void }) {
  const stored = value.trim();
  const shown = /^#[0-9a-fA-F]{6}$/.test(stored) ? stored : "#4c8dff";
  return (
    <div className="sdpi-item">
      <div className="sdpi-item-label">{label}</div>
      <input className="sdpi-item-value" type="color" value={shown} aria-label={label} onChange={(event) => onChange(event.target.value)} />
      <button className="sdpi-item-value" type="button" onClick={() => onChange("")}>
        Instance
      </button>
    </div>
  );
}

function TextField({
  label,
  value,
  onChange,
  listId,
  options
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  listId?: string;
  options?: string[];
}) {
  return (
    <div className="sdpi-item">
      <div className="sdpi-item-label">{label}</div>
      <input className="sdpi-item-value" type="text" list={listId} value={value} onChange={(event) => onChange(event.target.value)} />
      {listId && options && (
        <datalist id={listId}>
          {options.map((option) => (
            <option key={option} value={option} />
          ))}
        </datalist>
      )}
    </div>
  );
}

function targetMode(value: TargetSelector) {
  if (value.kind === "all") return "all";
  if (value.kind === "group") return `group:${value.id}`;
  if (value.ids.length === 1) return `instance:${value.ids[0]}`;
  return "multiple";
}

function selectorFromMode(mode: string, selected: string[]): TargetSelector {
  if (mode === "all") return { kind: "all" };
  if (mode === "multiple") return { kind: "instances", ids: selected };
  if (mode.startsWith("group:")) return { kind: "group", id: mode.slice("group:".length) };
  if (mode.startsWith("instance:")) return { kind: "instances", ids: [mode.slice("instance:".length)] };
  return { kind: "all" };
}

function catalogIdsFor(catalogs: LiveCatalog[], ids: string[]) {
  const wanted = ids.filter((id) => id);
  const matched = catalogs.filter((item) => wanted.includes(item.id) && item.inputs.length > 0);
  if (matched.length > 0) return matched.map((item) => item.id);
  const available = catalogs.filter((item) => item.inputs.length > 0);
  if (available.length > 0) return available.map((item) => item.id);
  return wanted;
}

function inputsFor(catalogs: LiveCatalog[], ids: string[]) {
  const byNumber = new Map<number, LiveInput>();
  for (const item of catalogs) {
    if (!ids.includes(item.id)) continue;
    for (const input of item.inputs) {
      const existing = byNumber.get(input.number);
      if (!existing) {
        byNumber.set(input.number, input);
        continue;
      }
      if (input.title && existing.title !== input.title && !existing.title.split(" / ").includes(input.title)) {
        byNumber.set(input.number, { ...existing, title: `${existing.title} / ${input.title}` });
      }
    }
  }
  return [...byNumber.values()].sort((left, right) => left.number - right.number);
}

function dynamicFor(catalogs: LiveCatalog[], ids: string[]) {
  const known = catalogs.find((item) => ids.includes(item.id) && item.dynamic && item.dynamic.some((slot) => slot.trim() !== ""));
  return known?.dynamic ?? ["", "", "", ""];
}

function mixesFor(catalogs: LiveCatalog[], ids: string[]) {
  const known = catalogs.filter((item) => ids.includes(item.id) && item.mixes.length > 0);
  if (known.length === 0) return [0];
  const present = new Set<number>();
  for (const item of known) {
    for (const mix of item.mixes) present.add(mix === 1 ? 0 : mix);
  }
  if (!present.has(0)) present.add(0);
  return [...present].sort((left, right) => left - right);
}

function inputLabel(input: LiveInput) {
  const title = input.title || input.shortTitle || input.key;
  return title ? `${input.number}: ${title}` : String(input.number);
}

function instancesForTarget(instances: InstanceConfig[], groups: TargetGroup[], target: TargetSelector) {
  if (target.kind === "group") {
    const group = groups.find((item) => item.id === target.id);
    return instances.filter((instance) => group?.members.includes(instance.id));
  }
  if (target.kind === "instances") return instances.filter((instance) => target.ids.includes(instance.id));
  return instances.filter((instance) => instance.enabled);
}

function statusColor(kind: string | undefined, fallback: string) {
  switch (kind) {
    case "connected":
      return "#3cba7a";
    case "connecting":
      return "#e2b15a";
    case "disabled":
      return "#6d7890";
    case "unreachable":
      return "#8a4a3a";
    default:
      return fallback;
  }
}
