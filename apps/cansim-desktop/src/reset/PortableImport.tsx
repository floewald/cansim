import {useEffect,useRef,useState} from 'react';
import {Button,Field,Input} from '@fluentui/react-components';
import {ProjectStore,type ImportPreview} from './project';

type Preview=ImportPreview & {arxmlSha256:string;panelSha256:string;bindingToken:string;panelDefinitionSha256:string;panel:{title:string;control_label:string;control_node:string;value_label:string;message:string;signal:string}};
export function PortableImport({store,disabled,onApplied}:{store:ProjectStore;disabled:boolean;onApplied:()=>void}) {
 const [path,setPath]=useState(''),[preview,setPreview]=useState<Preview|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState<string|null>(null);
 const generation=useRef(0), pending=useRef<string|null>(null);
 const discard=()=>{if(pending.current){store.discardPortablePreview(pending.current);pending.current=null;}};
 useEffect(()=>()=>{generation.current++;discard();},[]);
 async function inspect(selectedPath:string|null){const id=++generation.current;discard();setPreview(null);setError(null);setBusy(true);try{const p=await store.previewPortable(selectedPath);if(id!==generation.current){if(p)store.discardPortablePreview(p.bindingToken);return;}if(p){pending.current=p.bindingToken;setPreview(p);}else setError(store.state.error??'Cannot preview this folder.');}finally{if(id===generation.current)setBusy(false);}}
 return <section aria-label="Open portable project">
  <Field label="Folder containing project.json"><Input value={path} disabled={disabled||busy} onChange={(_,d)=>{setPath(d.value);discard();setPreview(null);}} /></Field>
  <Button disabled={disabled||busy||!path.trim()} onClick={()=>void inspect(path)}>Preview</Button> <Button disabled={disabled||busy} onClick={()=>void inspect(null)}>Use Door example</Button>
  {error&&<p role="alert">{error}</p>}{preview&&<div className="portable-preview"><h3>{JSON.parse(preview.document).name}</h3>
    <dl className="property-facts"><div><dt>Panel</dt><dd>{preview.panel.title}</dd></div><div><dt>Control</dt><dd>{preview.panel.control_label}</dd></div><div><dt>Signal</dt><dd>{preview.panel.message}.{preview.panel.signal}</dd></div></dl>
    <details><summary>Source fingerprints</summary><p>ARXML <code>{preview.arxmlSha256}</code></p><p>Python <code>{preview.panelSha256}</code></p><p>Panel <code>{preview.panelDefinitionSha256}</code></p></details>
    {store.dirty&&<p>The current unsaved draft will be replaced.</p>}
    <Button appearance="primary" disabled={disabled||busy} onClick={()=>{if(store.applyImport(preview)){pending.current=null;setPreview(null);onApplied();}else setError(store.state.error);}}>Open project</Button></div>}
 </section>;
}
