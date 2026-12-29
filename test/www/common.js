const zz=ms=>new Promise(r=>setTimeout(r,ms));
async function stt(blob){return (await fetch('/asr',{method:'POST',body:blob})).text();}
// Đóng vai người dùng làm mẫu khi tiện ích vào chế độ học.
function run(_,demo){addEventListener('message',e=>{if(e.data?.voiceBridge==='in'&&e.data.m.learn)setTimeout(demo,400)})}
HTMLElement.prototype.userClick=function(){for(const t of['pointerdown','pointerup'])this.dispatchEvent(new PointerEvent(t,{bubbles:true,composed:true}));this.click()};
