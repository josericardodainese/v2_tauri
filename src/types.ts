export interface Project {id:string;name:string;path:string;favorite:boolean}
export interface Snippet {id:string;title:string;language:string;code:string}
export interface Task {id:string;title:string;done:boolean}
export interface Endpoint {id:string;name:string;url:string}
export interface Focus {minutes:number;deadline:number|null;completed:number}
export interface Deck {projects:Project[];snippets:Snippet[];tasks:Task[];endpoints:Endpoint[];notes:string;focus:Focus}
export interface Snapshot {cpu:number;memoryUsed:number;memoryTotal:number;swapUsed:number;swapTotal:number;hostname:string;os:string;uptime:number;cores:number;processes:{pid:number;name:string;cpu:number;memory:number}[];disks:{name:string;mount:string;total:number;available:number}[];network:{name:string;received:number;transmitted:number}[]}
export interface ProjectInfo {isGit:boolean;branch:string;changes:string[];entries:{name:string;directory:boolean}[];error:string|null}
export interface Probe {status:number|null;latencyMs:number;error:string|null}
export const emptyDeck:Deck={projects:[],snippets:[],tasks:[],endpoints:[],notes:'',focus:{minutes:25,deadline:null,completed:0}};
