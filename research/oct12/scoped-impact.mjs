import { LocalBackend } from 'file:///C:/Users/pc/AppData/Roaming/npm/node_modules/gitnexus/dist/mcp/local/local-backend.js';
const b=new LocalBackend();try{await b.init();for(const [target,file_path] of JSON.parse(process.argv[2])){const r=await b.callTool('impact',{target,file_path,direction:'upstream',repo:'chimera'});console.log(JSON.stringify(r));}}finally{await b.dispose();}process.exit(0);
