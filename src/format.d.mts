import type { Focus } from './types';
export function bytes(n:number):string;
export function percent(n:number,total:number):number;
export function clock(seconds:number):string;
export function validHttp(value:string):boolean;
export function remaining(focus:Focus,now:number):number;
