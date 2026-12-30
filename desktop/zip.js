// Store UTF-8 text entries without compression. Only fixed, flat filenames.
function analysisZip(files) {
  const enc=new TextEncoder(),parts=[],directory=[]
  let offset=0,dirSize=0
  const table=Uint32Array.from({length:256},(_,n)=>{
    for(let bit=0;bit<8;bit++) n=(n>>>1)^((n&1)?0xedb88320:0)
    return n>>>0
  })
  const header=(magic,length)=>{
    const view=new DataView(new ArrayBuffer(length))
    view.setUint32(0,magic,true)
    return view
  }
  for(const [name,text] of Object.entries(files)) {
    if(!/^[a-zA-Z0-9_-]+\.(md|html|json)$/.test(name))throw Error('Invalid filename')
    const filename=enc.encode(name),body=enc.encode(text)
    if(offset+body.length>64*1024*1024)throw Error('Package too large')
    let crc=0xffffffff
    for(const byte of body)crc=table[(crc^byte)&255]^(crc>>>8)
    const local=header(0x04034b50,30)
    local.setUint16(4,20,true)
    local.setUint16(6,0x800,true)
    local.setUint16(12,33,true) // fixed DOS date, 1980-01-01
    local.setUint32(14,~crc,true)
    local.setUint32(18,body.length,true)
    local.setUint32(22,body.length,true)
    local.setUint16(26,filename.length,true)
    const central=header(0x02014b50,46)
    central.setUint16(4,20,true)
    new Uint8Array(central.buffer).set(new Uint8Array(local.buffer,4,26),6)
    central.setUint32(42,offset,true)
    parts.push(local.buffer,filename,body)
    directory.push(central.buffer,filename)
    offset+=30+filename.length+body.length
    dirSize+=46+filename.length
  }
  const end=header(0x06054b50,22)
  end.setUint16(8,directory.length/2,true)
  end.setUint16(10,directory.length/2,true)
  end.setUint32(12,dirSize,true)
  end.setUint32(16,offset,true)
  return new Blob([...parts,...directory,end.buffer],{type:'application/zip'})
}
