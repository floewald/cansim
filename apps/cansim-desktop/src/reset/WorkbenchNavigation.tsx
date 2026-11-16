import {Button,Menu,MenuDivider,MenuItem,MenuList,MenuPopover,MenuTrigger,Tab,TabList} from '@fluentui/react-components';
export function WorkbenchNavigation({name,dirty,workspace,disabled,onWorkspace,onNew,onDemo,onOpen,onFolder,onSave,onSource,onSettings,onRecordings,capture=false}:{
 name:string;dirty:boolean;workspace:string;disabled:boolean;capture?:boolean;onWorkspace:(name:string)=>void;
 onRecordings?:()=>void;onNew:()=>void;onDemo?:()=>void;onOpen:()=>void;onFolder:()=>void;onSave:()=>void;onSource:()=>void;onSettings:()=>void;
}) {
 return <header className="reset-title"><strong>CANSIM</strong>
  <Menu><MenuTrigger disableButtonEnhancement><Button appearance="subtle">{capture?'Capture ▾':'Project ▾'}</Button></MenuTrigger><MenuPopover><MenuList>{!capture&&<>
   <MenuItem disabled={disabled} onClick={onNew}>New from motor example</MenuItem>
   <MenuItem disabled={disabled||!onDemo} onClick={onDemo}>Open signed CAN demo</MenuItem>
   <MenuItem disabled={disabled} onClick={onFolder}>Open project folder…</MenuItem>
   <MenuItem disabled={disabled} onClick={onOpen}>Open saved version…</MenuItem>
   <MenuItem disabled={disabled} onClick={onSave}>Save project version</MenuItem>
   <MenuDivider/><MenuItem onClick={onSource}>Configuration source…</MenuItem>
   <MenuItem disabled={disabled||!onRecordings} onClick={onRecordings}>Saved recordings…</MenuItem><MenuDivider/></>}<MenuItem onClick={onSettings}>Settings…</MenuItem>
  </MenuList></MenuPopover></Menu>
  <span className="reset-title-divider"/><span className="project-title" title={name}>{name}</span><span className="project-save-state">{capture?'Separate capture settings':dirty?'Unsaved changes':'Saved'}</span>
  <TabList selectedValue={workspace} onTabSelect={(_,data)=>onWorkspace(String(data.value))} aria-label="Workspace"><Tab value="bench">Bench</Tab><Tab value="tickets">Tickets</Tab><Tab value="run">Run</Tab></TabList>
 </header>;
}
