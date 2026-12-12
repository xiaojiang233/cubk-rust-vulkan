const canvas = document.querySelector('canvas')
const status = document.querySelector('output')
const gl = canvas.getContext('webgl2', {alpha:false})
const key = 'fishing-crab-master-v1'
const decoder = new TextDecoder()
let wasm
const bytes = (ptr,len) => new Uint8Array(wasm.memory.buffer,ptr,len)
const string = (ptr,len) => decoder.decode(bytes(ptr,len))
const sounds = new Map()
const last = new Map()
let muted = false

async function graphics(){
  if (!gl || gl.getParameter(gl.MAX_TEXTURE_SIZE)<8192) throw Error('需要 WebGL 2 和 8192 像素纹理支持')
  const program = gl.createProgram()
  for(const stage of ['vert','frag']){
    const vertex = stage==='vert'
    const shader = gl.createShader(vertex?gl.VERTEX_SHADER:gl.FRAGMENT_SHADER)
    const source = await (await fetch('sprite.'+stage)).text()
    gl.shaderSource(shader,source.replace('#version 450','#version 300 es\nprecision highp float;')
      .replace(/layout\(push_constant\)[^]*?} pc;/,'uniform vec2 shake; uniform vec4 clip; const vec2 screen=vec2(1280.,720.);')
      .replaceAll('pc.','').replace('p.y / screen.y * 2.0 - 1.0','1.0 - p.y / screen.y * 2.0')
      .replace(/layout\([^)]*\) /g,''))
    gl.compileShader(shader)
    if(!gl.getShaderParameter(shader,gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(shader))
    gl.attachShader(program,shader)
  }
  ;['in_pos','in_uv','in_color','in_tex'].forEach((name,index)=>gl.bindAttribLocation(program,index,name))
  gl.linkProgram(program)
  if(!gl.getProgramParameter(program,gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program))
  gl.useProgram(program)
  const uniform = name=>gl.getUniformLocation(program,name)
  const shake=uniform('shake'), clip=uniform('clip')
  gl.uniform1i(uniform('font_tex'),1)
  gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer())
  for(const [index,size,offset] of [[0,2,0],[1,2,8],[2,4,16],[3,1,32]]){
    gl.enableVertexAttribArray(index)
    gl.vertexAttribPointer(index,size,gl.FLOAT,false,36,offset)
  }
  gl.enable(gl.BLEND)
  gl.blendFunc(gl.ONE,gl.ONE_MINUS_SRC_ALPHA)
  return {
    upload(slot,width,height,ptr){
      gl.activeTexture(gl.TEXTURE0+slot)
      gl.bindTexture(gl.TEXTURE_2D,gl.createTexture())
      gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR)
      gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,width,height,0,gl.RGBA,gl.UNSIGNED_BYTE,bytes(ptr,width*height*4))
    },
    patch(left,top,width,height,ptr){
      gl.pixelStorei(gl.UNPACK_ROW_LENGTH,4096)
      gl.texSubImage2D(gl.TEXTURE_2D,0,left,top,width,height,gl.RGBA,gl.UNSIGNED_BYTE,
        bytes(ptr+(top*4096+left)*4,((height-1)*4096+width)*4))
    },
    begin(ptr,count){
      gl.clear(gl.COLOR_BUFFER_BIT)
      gl.bufferData(gl.ARRAY_BUFFER,bytes(ptr,count*36),gl.STREAM_DRAW)
    },
    batch(first,count,horizontal,vertical,mode,edge){
      gl.uniform2f(shake,horizontal,vertical)
      gl.uniform4f(clip,mode,edge,0,0)
      gl.drawArrays(gl.TRIANGLES,first,count)
    },
    grade(saturation,contrast,hue){
      canvas.style.filter='saturate('+saturation+') contrast('+contrast+') hue-rotate('+hue+'rad)'
    }
  }
}

async function start(){
  const env = {
    ...await graphics(),
    seed:()=>crypto.getRandomValues(new Uint32Array(1))[0],
    visit:()=>window.open('https://cubk.cn','_blank','noopener'),
    load(ptr,len){
      try{
        const data=new TextEncoder().encode(localStorage.getItem(key)||'')
        bytes(ptr,len).set(data)
        return data.length
      }catch{return 0}
    },
    store(ptr,len){try{localStorage.setItem(key,string(ptr,len))}catch{}},
    clip(ptr,len,data,size){
      sounds.set(string(ptr,len),URL.createObjectURL(new Blob([bytes(data,size)],{type:'audio/mpeg'})))
    },
    mute:value=>muted=value,
    sound(ptr,len,gap,rate,volume){
      const name=string(ptr,len), now=performance.now()
      if(muted || now-(last.get(name)??-Infinity)<gap*1000)return
      last.set(name,now)
      const audio=new Audio(sounds.get(name))
      audio.volume=volume
      audio.playbackRate=rate
      audio.play().catch(()=>{})
    }
  }
  const result=await WebAssembly.instantiateStreaming(fetch('diaoxie_web.wasm'),{env})
  wasm=result.instance.exports
  wasm.tick(0)
  status.hidden=true
  function pointer(event,action){
    const rect=canvas.getBoundingClientRect()
    wasm.input(action,(event.clientX-rect.left)*1280/rect.width,(event.clientY-rect.top)*720/rect.height)
  }
  canvas.onpointerdown=event=>{canvas.setPointerCapture(event.pointerId);pointer(event,1)}
  canvas.onpointermove=event=>pointer(event,0)
  canvas.onpointerup=canvas.onpointercancel=window.onblur=()=>wasm.input(2,0,0)
  canvas.oncontextmenu=event=>event.preventDefault()
  window.onpagehide=()=>wasm.input(5,0,0)
  window.onkeydown=event=>{
    const key=event.key.toLowerCase()
    if(key==='m')wasm.input(4,0,0)
    if(['a','arrowleft','d','arrowright'].includes(key))wasm.input(3,key==='a'||key==='arrowleft'?-1:1,0)
  }
  let lastFrame=performance.now()
  function frame(now){
    wasm.tick((now-lastFrame)/1000)
    lastFrame=now
    requestAnimationFrame(frame)
  }
  requestAnimationFrame(frame)
}
start().catch(error=>{status.textContent='启动失败：'+error;console.error(error)})
