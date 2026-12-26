import {mkdir,copyFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {spawnSync} from 'node:child_process';
import {cache,root} from './test-env.mjs';
const destination=process.env.INJECTRA_PREPARATION_TOOLS??resolve(cache,'preparation-tools');
await mkdir(destination,{recursive:true});
for(const name of ['package.json','package-lock.json'])await copyFile(resolve(root,'crates/preparation/tools',name),resolve(destination,name));
const args=['ci','--no-audit','--no-fund'];
const [cmd,...argv]=process.platform==='win32'
 ?[process.env.ComSpec||'cmd.exe','/d','/c','npm.cmd',...args]
 :['npm',...args];
const result=spawnSync(cmd,argv,{stdio:'inherit',cwd:destination});
if(result.error)throw result.error;process.exitCode=result.status??1;
