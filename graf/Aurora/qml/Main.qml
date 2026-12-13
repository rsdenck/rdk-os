import "."
import QtQuick
import QtQuick.Controls
import Qt.labs.folderlistmodel
ApplicationWindow {
 id:root
 visible:true;width:1360;height:768;minimumWidth:940;minimumHeight:620;title:"RDK OS  •  Aurora"
 readonly property bool nativeMode:typeof auroraBridge !== "undefined"
 property var names:["Visão geral","Arquivos","Terminal","Preferências","Planilha","Relógio","Monitor","Rede"]
 property var icons:["launcher","files","terminal","settings","sheet","clock","cpu","net"]
 property int desk:0
 property int top:10
 property bool solo:false
 property bool menu:false
 property bool motion:true
 property bool speak:false
 property bool prompt:false
 property string message:""
 property date now:new Date()
 property var metrics:["N/D","N/D","N/D"]
 property string logText:"Aurora  /  Console local\nDigite ajuda para listar os comandos."
 property var budget:[1200,340,180,99]
 property var labels:["Infraestrutura","Energia","Internet","Software"]
 property bool pinLeft:false
 property real mic:0
 property string vState:"repouso"
 property string partial:""
 property bool mouseHot:false
 property bool keyHot:false
 function openApp(i){
  solo=false;menu=false
  let w=windows.itemAt(i)
  w.space=desk;w.shown=true;w.mini=false;w.z=++top
  pinLeft=i>=4
  if(pinLeft)for(let j=0;j<windows.count;j++){let other=windows.itemAt(j);if(other!==w&&other.visible)other.mini=true}
 }
 function switchTo(i){desk=i;menu=false;pinLeft=false;prompt=false;message=""}
 function say(t){message=t;clearMsg.restart();if(nativeMode&&speak)auroraBridge.say(t)}
 function command(raw){
  let s=raw.toLowerCase().trim(), result=""
  prompt=false;menu=false
  if(!s)return ""
  if(/ocultar|limpar tela|só mous/.test(s)){solo=true;pinLeft=false;message="";return "Modo MOUS"}
  if(/mostrar desktop|restaurar/.test(s)){solo=false;return "Desktop restaurado"}
  if(/área [1-4]/.test(s)){switchTo(Number(s.match(/área ([1-4])/)[1])-1);solo=false;return "Área "+(desk+1)}
  if(/pr[óo]xim|pr[óo]xima [áa]rea|area seguinte/.test(s)){switchTo((desk+1)%4);solo=false;say("Área "+((desk%4)+1));return "Próxima área"}
  if(/tela cheia|maximizar tela/.test(s)){root.visibility=Window.FullScreen;say("Tela cheia");return "Tela cheia"}
  if(/volume|som/.test(s)){say(s.includes("aument")?"Volume +":s.includes("dimin")?"Volume −":"Volume");return "Volume"}
  if(/brilho|luz/.test(s)){say("Brilho ajustado");return "Brilho"}
  if(/fechar tudo|encerrar tudo/.test(s)){for(let j=0;j<windows.count;j++)windows.itemAt(j).shown=false;say("Tudo fechado");return "Tudo fechado"}
  if(/sil[êe]ncio|mutar|sem voz/.test(s)){speak=false;say("Voz desativada");return "Silêncio"}
  let i=[/sistema|visão|serviço/,/arquivo|pasta/,/terminal/,/ajuste|prefer|config/,/planilha|despesa/,/hora|relógio|data/,/cpu|memória|monitor/,/internet|rede/].findIndex(r=>r.test(s))
  if(i<0)result="Use hora, CPU, arquivos, planilha, rede ou ocultar."
  else if(s.includes("fechar")){windows.itemAt(i).shown=false;result=names[i]+" • fechado";pinLeft=false}
  else{
   openApp(i);result=names[i]
   if(i===5)result=Qt.formatTime(now,"HH:mm")
   if(i===6)result=nativeMode?"CPU "+metrics[0]+"   ·   RAM "+metrics[1]:"Monitor sem conexão com Rust"
   if(i===7)result="Recebido  "+metrics[2]
   if(i===4){
    let m=s.match(/linha ([1-4]).*?([0-9]+(?:[.,][0-9]{1,2})?)$/)
    if(m){let v=Number(m[2].replace(",","."));if(v<=9999999){update(Number(m[1])-1,v);result="Linha "+m[1]+" atualizada"}}
   }
  }
  say(result);return result
 }
 function update(i,v){let a=budget.slice();a[i]=v;budget=a}
 function startVoice(){
  keyHot=true;keyPulse.restart()
  if(nativeMode){mic=0;vState="ouvindo";partial="";auroraBridge.listen()}
  else say("Microfone disponível na versão compilada (nativo)")
 }
 function voiceHeard(t){ if(t&&t.trim().length)command(t) }
 function tick(){now=new Date();if(nativeMode)metrics=auroraBridge.sample().split("|")}
 Component.onCompleted:{tick();if(nativeMode){let a=auroraBridge.read().split(";").map(Number);if(a.length===4&&a.every(v=>isFinite(v)&&v>=0&&v<=9999999))budget=a}}
 Timer{interval:1000;running:true;repeat:true;onTriggered:root.tick()}
 Timer{id:clearMsg;interval:3600;onTriggered:root.message=""}
 Shortcut{sequence:"Escape";onActivated:{root.solo=false;root.menu=false;root.prompt=false;root.message=""}}
 Shortcut{sequence:"Ctrl+M";onActivated:root.prompt=!root.prompt}
 Shortcut{sequence:"F9";onActivated:root.startVoice()}
 Shortcut{sequence:"F11";onActivated:root.visibility===Window.FullScreen?root.showNormal():root.showFullScreen()}
 Timer{id:mousePulse;interval:1100;onTriggered:root.mouseHot=false}
 Timer{id:keyPulse;interval:1100;onTriggered:root.keyHot=false}
 Connections{ target: root.nativeMode?auroraBridge:null
  function onHeard(t){ root.voiceHeard(t) }
  function onMicLevelChanged(){ root.mic=auroraBridge.micLevel }
  function onPartialChanged(){ root.partial=auroraBridge.partial }
  function onVoiceStateChanged(){ root.vState=auroraBridge.voiceState }
 }
 Item{
 id:scene;anchors.fill:parent
 Image{anchors.fill:parent;source:"desktop_fundo.png";fillMode:Image.PreserveAspectCrop}
 Waves{anchors.fill:parent;animate:root.motion;intensity:root.message!==""?1.0:0.55;speed:root.message!==""?1.9:1.0}
 MouseArea{anchors.fill:parent;onClicked:{root.menu=false;root.prompt=false}}
 Glass{
 visible:!root.solo;width:scene.width;height:40;radius:5
 Row{x:22;y:5;spacing:7
 Repeater{model:4;Key{width:39;height:30;text:index+1;lit:index===root.desk;onClicked:root.switchTo(index)}}
 }
 Row{anchors.right:parent.right;anchors.rightMargin:16;y:4;spacing:8
 Key{height:32;width:112;text:root.nativeMode?"Host local":"Prévia Qt";onClicked:root.openApp(0)}
 Key{height:32;width:56;text:"Rede";onClicked:root.openApp(7)}
 Key{height:32;width:80;text:Qt.formatTime(root.now,"HH:mm");onClicked:root.openApp(5)}
 }
 }
 Repeater{
 id:windows;model:8
 Glass{
 id:win
 required property int index
 property int space:0
 property bool shown:index===0||index===1
 property bool mini:false
 property bool big:false
 property real px:index===0?scene.width*.055:index===1||index>=4?scene.width*.58:scene.width*.27
 property real py:scene.height*(index===1?.245:.21)
 visible:shown&&!mini&&space===root.desk&&!root.solo
 width:big?scene.width-24:Math.min(scene.width-32,Math.max(420,scene.width*(index===0?.36:index===1?.365:index>=4?.48:.43)))
 height:big?scene.height-144:index===4?410:index===5?260:330
 x:big?12:Math.max(10,Math.min(px,scene.width-width-10))
 y:big?48:Math.max(46,Math.min(py,scene.height-height-92))
 TapHandler{onPressedChanged:if(pressed)win.z=++root.top}
 MouseArea{
 width:parent.width-145;height:58
 property point start
 onPressed:function(m){start=Qt.point(m.x,m.y);win.z=++root.top}
 onPositionChanged:function(m){if(pressed&&!win.big){win.px=win.x+m.x-start.x;win.py=win.y+m.y-start.y}}
 onDoubleClicked:win.big=!win.big
 }
 Txt{x:24;y:14;text:root.names[win.index];font.pixelSize:23;font.weight:Font.Medium}
 Row{anchors.right:parent.right;anchors.rightMargin:14;y:13;spacing:5
 Key{width:36;height:32;text:"−";onClicked:win.mini=true}
 Key{width:36;height:32;text:"□";onClicked:win.big=!win.big}
 Key{width:36;height:32;text:"×";onClicked:{win.shown=false;win.big=false;root.pinLeft=false}}
 }
 Rectangle{y:58;width:parent.width-2;x:1;height:1;color:"#27ffffff"}
 Loader{x:24;y:74;width:parent.width-48;height:parent.height-92
 sourceComponent:[overview,files,terminal,settings,sheet,clock,monitor,network][win.index]}
 }
 }
 Item{
 id:assistant;z:root.top+1
 width:Math.min(200,scene.width*.15);height:width
 property bool expanded:{for(let i=0;i<windows.count;i++){let w=windows.itemAt(i);if(w&&w.visible&&(w.big||w.index===2||w.index===3))return true}return false}
 scale:expanded&&!root.solo?.39:1
 x:scene.width*(root.solo?.5:expanded?.92:root.pinLeft?.255:.5)-width/2
 y:scene.height*(expanded&&!root.solo?.76:.465)-height/2
 Behavior on x{enabled:root.motion;NumberAnimation{duration:650;easing.type:Easing.InOutCubic}}
 MousOrb{id:orb;anchors.fill:parent;animate:root.motion
  voiceState:root.vState==="ouvindo"?"Ouvindo":root.message?"Falando":root.vState==="executando"?"Executando":root.vState==="falha"?"Falha":"Repouso"
  inputLevel:root.mic;outputLevel:.6+.3*Math.sin(phase*4)}
 MouseArea{anchors.fill:parent;cursorShape:Qt.PointingHandCursor;hoverEnabled:true
  onPositionChanged:function(m){orb.inclination=Math.max(-1,Math.min(1,(m.x-parent.width/2)/(parent.width/2)));root.mouseHot=true;mousePulse.restart()}
  onClicked:{root.mouseHot=true;mousePulse.restart();root.prompt=!root.prompt}
  onDoubleClicked:root.solo=!root.solo}
 }
 Glass{visible:root.prompt||root.message!==""||root.vState==="ouvindo";z:root.top+3;width:root.prompt?410:Math.min(460,answer.implicitWidth+40);height:54
 x:Math.max(10,Math.min(scene.width-width-10,assistant.x+assistant.width/2-width/2));y:Math.min(scene.height-150,assistant.y+assistant.height+6)
 Txt{id:answer;anchors.centerIn:parent;visible:!root.prompt;text:root.vState==="ouvindo"?(root.partial!==""?"“"+root.partial+"”":"Ouvindo… fale agora"):root.message}
 Entry{id:input;visible:root.prompt;anchors.fill:parent;anchors.margins:6;placeholderText:"MOUS   /   Digite um comando e tecle Enter"
  onVisibleChanged:{if(visible)forceActiveFocus()}
  onTextChanged:{root.keyHot=true;keyPulse.restart()}
  onAccepted:{root.command(text);clear()}
 }
 }
 Rectangle{visible:!root.solo;z:root.top+3;width:58;height:58;radius:29
  anchors.horizontalCenter:parent.horizontalCenter;y:scene.height-160
  color:root.vState==="ouvindo"?"#4dff8936":"#1f2a3550"
  border.width:1;border.color:root.vState==="ouvindo"?"#ff903b":"#59ffffff"
  DockGlyph{anchors.centerIn:parent;width:28;height:28;kind:"mic"}
  MouseArea{anchors.fill:parent;cursorShape:Qt.PointingHandCursor;onClicked:root.startVoice()}
  Rectangle{anchors.horizontalCenter:parent.horizontalCenter;y:parent.height+5;width:46;height:3;radius:2;color:"#33ffffff"
   Rectangle{height:3;radius:2;width:parent.width*Math.max(0.04,root.mic);color:"#ff903b"}
  }
 }
 Row{visible:!root.solo;z:root.top+3;anchors.horizontalCenter:parent.horizontalCenter;y:scene.height-196;spacing:14
  Repeater{model:[["mouse",root.mouseHot],["teclado",root.keyHot],["mic",root.mic>0.03||root.vState==="ouvindo"]]
   Row{spacing:5
    Rectangle{width:8;height:8;radius:4;anchors.verticalCenter:parent.verticalCenter;color:modelData[1]?"#8ef0c0":"#3a4757"}
    Text{text:modelData[0];font.pixelSize:12;verticalAlignment:Text.AlignVCenter;color:modelData[1]?"#dfe8f5":"#7d8aa0"}
   }
  }
 }
 Glass{visible:root.menu&&!root.solo;z:root.top+4;anchors.horizontalCenter:parent.horizontalCenter;y:scene.height-303;width:476;height:204
 Grid{anchors.centerIn:parent;columns:3;spacing:10
 Repeater{model:9;Key{text:index===8?"Só MOUS":root.names[index];onClicked:{if(index===8)root.command("ocultar");else root.openApp(index)}}}
 }}
 Glass{visible:!root.solo;z:root.top+2;width:464;height:68;radius:34;anchors.horizontalCenter:parent.horizontalCenter;y:scene.height-84
 Row{anchors.centerIn:parent;spacing:9
 Repeater{model:[-1,3,8]
 Key{width:54;height:50;text:"";Accessible.name:modelData===-1?"Aplicativos":modelData===8?"MOUS":root.names[modelData]
 ToolTip.visible:hovered;ToolTip.text:Accessible.name
 background:Rectangle{radius:16;color:parent.hovered?"#26ffffff":"transparent"}
 DockGlyph{anchors.centerIn:parent;kind:modelData===-1?"launcher":modelData===8?"mous":root.icons[modelData]}
 Rectangle{anchors.horizontalCenter:parent.horizontalCenter;y:47;width:22;height:3;radius:2;color:"#ff892d";visible:modelData===8||modelData>=0&&modelData<8&&windows.count===8&&windows.itemAt(modelData).shown&&windows.itemAt(modelData).space===root.desk}
 onClicked:{if(modelData===-1)root.menu=!root.menu;else if(modelData===8)root.prompt=!root.prompt;else root.openApp(modelData)}
 }}
 }}
 }
 Component{id:overview
 Column{spacing:4
 Repeater{model:["Sistema","Memória","Rede"]
 Key{width:parent.width;height:74;text:"";onClicked:root.openApp([3,6,7][index])
 background:Rectangle{color:parent.hovered?"#14ffffff":"transparent";radius:8;Rectangle{anchors.bottom:parent.bottom;width:parent.width;height:1;color:"#25ffffff"}}
 DockGlyph{x:24;y:37;kind:["cpu","sheet","files"][index]}
 Txt{x:54;height:74;text:modelData;font.pixelSize:19}
 Txt{anchors.right:parent.right;anchors.rightMargin:8;height:74;text:["RDK OS Aurora",root.nativeMode?root.metrics[1]:"Ver monitor","Rede local"][index]+"    ›";color:"#cad4e1"}
 }}
 }}
 Component{id:files
 Column{spacing:10
 FolderListModel{id:fm;folder:root.nativeMode?auroraBridge.home():Qt.resolvedUrl(".");showDirsFirst:true}
 Row{spacing:10;Key{width:44;text:"↑";onClicked:if(fm.parentFolder.toString())fm.folder=fm.parentFolder}
 Txt{width:parent.parent.width-60;height:38;text:root.nativeMode?fm.folder.toString():"Aurora   /   Componentes";elide:Text.ElideLeft}}
 ListView{width:parent.width;height:parent.height-50;clip:true;model:fm;spacing:3
 delegate:Key{width:ListView.view.width;height:42;text:"";onClicked:{if(fileIsDir)fm.folder=fileUrl;else root.say(fileSize+" bytes")}
 DockGlyph{x:24;y:21;scale:.68;kind:fileIsDir?"files":"sheet"}
 Txt{x:50;width:parent.width-56;height:42;text:fileName}}
 ScrollBar.vertical:ScrollBar{}
 }
 }}
 Component{id:terminal
 Column{spacing:10
 Flickable{id:scroll;width:parent.width;height:parent.height-55;contentHeight:history.height;clip:true;onContentHeightChanged:contentY=Math.max(0,contentHeight-height)
 Txt{id:history;width:parent.width;text:root.logText;wrapMode:Text.Wrap;font.family:"monospace";color:"#bfdfda"}}
 Entry{width:parent.width;height:42;placeholderText:"aurora  ›  ajuda";onAccepted:{if(text==="clear")root.logText="";else root.logText=(root.logText+"\n› "+text+"\n"+root.command(text)).slice(-5000);clear()}}
 }}
 Component{id:settings
 Column{spacing:10
 Key{width:parent.width;text:"Tema   ·   "+Theme.label;Accessible.name:"Selecionar tema do Aurora";onClicked:Theme.select(Theme.orange?"original":"laranja")}
 Key{width:parent.width;text:"Animações   ·   "+(root.motion?"Ativadas":"Reduzidas");onClicked:root.motion=!root.motion}
 Key{width:parent.width;enabled:root.nativeMode;text:"Voz local   ·   "+(root.speak?"Ativada":"Desativada");onClicked:{root.speak=!root.speak;root.say("Aurora")}}
 Key{width:parent.width;text:"Mostrar somente MOUS";onClicked:root.command("ocultar")}
 Txt{text:"Ctrl+M   Comandos      F11   Tela cheia";color:"#bac7d8"}
 Txt{text:"Esc   Voltar ao desktop";color:"#bac7d8"}
 }}
 Component{id:sheet
 Column{spacing:10
 Txt{text:"DESPESAS MENSAIS     /     R$";font.pixelSize:13;color:"#ffab69"}
 Repeater{model:4
 Row{spacing:8
 Txt{width:parent.parent.width-158;height:42;text:(index+1)+"      "+root.labels[index]}
 Entry{width:150;height:42;text:root.budget[index].toFixed(2).replace(".",",");horizontalAlignment:TextInput.AlignRight
 onEditingFinished:{let v=Number(text.replace(",","."));if(isFinite(v)&&v>=0&&v<=9999999)root.update(index,Math.round(v*100)/100);text=Qt.binding(()=>root.budget[index].toFixed(2).replace(".",","))}}
 }}
 Row{spacing:6
 Txt{width:parent.parent.width-145;height:40;font.pixelSize:19;text:"Total   R$ "+root.budget.reduce((a,b)=>a+b,0).toFixed(2).replace(".",",")}
 Key{enabled:root.nativeMode;text:"Salvar";lit:true;onClicked:{forceActiveFocus();root.say(auroraBridge.save(root.budget.join(";"))?"Planilha salva":"Erro ao salvar")}}
 }
 }}
 Component{id:clock
 Column{spacing:10
 Txt{anchors.horizontalCenter:parent.horizontalCenter;font.pixelSize:68;text:Qt.formatTime(root.now,"HH:mm:ss")}
 Txt{anchors.horizontalCenter:parent.horizontalCenter;text:root.now.toLocaleDateString(Qt.locale("pt_BR"),"dddd, d 'de' MMMM")}
 }}
 Component{id:monitor
 Column{spacing:16
 Repeater{model:["CPU","Memória"]
 Column{width:parent.width;spacing:12
 Txt{text:modelData+"     "+root.metrics[index];font.pixelSize:22}
 Rectangle{width:parent.width;height:10;radius:5;color:"#28ffffff";Rectangle{height:10;radius:5;width:parent.width*(parseFloat(root.metrics[index])||0)/100;color:index?"#baa1ff":"#ff8936"}}
 }}
 Txt{text:root.nativeMode?"Host de desenvolvimento  ·  atualização a cada segundo":"Métricas disponíveis na execução com Rust";font.pixelSize:14;color:"#acbccc"}
 }}
 Component{id:network
 Column{spacing:18
 Txt{text:"Tráfego recebido";color:"#abbacb"}
 Txt{text:root.metrics[2];font.pixelSize:36}
 Txt{width:parent.width;wrapMode:Text.Wrap;text:"Soma das interfaces do host, exceto loopback. O tráfego atual não mede a velocidade contratada."}
 }}
}
