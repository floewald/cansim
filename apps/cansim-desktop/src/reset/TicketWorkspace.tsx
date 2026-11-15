import {useState} from 'react';
import {JiraTicket} from '../JiraTicket';
import {ScenarioEditor} from './ScenarioEditor';
import {LocalTicket} from '../LocalTicket';
export function TicketWorkspace(){
 const [view,setView]=useState('scenarios');
 return <section className="ticket-workspace" aria-label="Tickets">
  <div className="ticket-tabs" role="tablist" aria-label="Ticket tools">
   <button role="tab" aria-selected={view==='scenarios'} aria-controls="ticket-scenarios" id="ticket-scenarios-tab" onClick={()=>setView('scenarios')}>Scenarios</button>
   <button role="tab" aria-selected={view==='checks'} aria-controls="ticket-checks" id="ticket-checks-tab" onClick={()=>setView('checks')}>Local checks</button>
   <button role="tab" aria-selected={view==='jira'} aria-controls="ticket-jira" id="ticket-jira-tab" onClick={()=>setView('jira')}>Jira import</button>
  </div>
  {/* Keep authored inputs and results when switching views; opening runs nothing. */}
  <div role="tabpanel" id="ticket-scenarios" aria-labelledby="ticket-scenarios-tab" hidden={view!=='scenarios'}><ScenarioEditor/></div>
  <div role="tabpanel" id="ticket-checks" aria-labelledby="ticket-checks-tab" hidden={view!=='checks'}><LocalTicket/></div>
  <div role="tabpanel" id="ticket-jira" aria-labelledby="ticket-jira-tab" hidden={view!=='jira'}><JiraTicket/></div>
 </section>;
}
