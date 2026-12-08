export function bytes(n){if(!Number.isFinite(n)||n<0)return '—';if(n<1024)return n+' B';const u=['KiB','MiB','GiB','TiB'];let i=-1;do{n/=1024;i++;}while(n>=1024&&i<u.length-1);return n.toFixed(n<10?1:0)+' '+u[i];}
export function percent(n,total){return total>0?Math.max(0,Math.min(100,n/total*100)):0;}
export function clock(seconds){const n=Math.max(0,Math.ceil(seconds));return String(Math.floor(n/60)).padStart(2,'0')+':'+String(n%60).padStart(2,'0');}
export function validHttp(value){try{const u=new URL(value);return ['http:','https:'].includes(u.protocol)&&!!u.hostname&&!u.username&&!u.password;}catch{return false;}}
export function remaining(focus,now){return focus.deadline===null?focus.minutes*60:Math.max(0,Math.ceil((focus.deadline-now)/1000));}
