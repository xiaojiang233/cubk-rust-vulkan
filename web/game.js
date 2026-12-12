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
