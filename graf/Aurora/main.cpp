#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QDir>
#include <QProcess>
#include <QProcessEnvironment>
#include <QUrl>
#include <QByteArray>
#include <QFile>
#include <QIcon>
#include <QDebug>
#include <unistd.h>
extern "C" char *aurora(int,const char*);
extern "C" void aurora_free(char*);
class Bridge:public QObject{
 Q_OBJECT
 Q_PROPERTY(double micLevel READ micLevel NOTIFY micLevelChanged)
 Q_PROPERTY(QString partial READ partial NOTIFY partialChanged)
 Q_PROPERTY(QString voiceState READ voiceState NOTIFY voiceStateChanged)
 Q_PROPERTY(bool voiceReady READ voiceReady NOTIFY voiceReadyChanged)
 QProcess speech;
 QProcess voice;
 QByteArray vbuf;
 double m_level=0;
 QString m_partial;
 QString m_state="repouso";
 bool m_ready=false;
 bool m_started=false;
 QString call(int op,QString s={}){
  auto raw=aurora(op,s.toUtf8().constData());
  auto out=QString::fromUtf8(raw);
  aurora_free(raw);
  return out;
 }
 void startVoice(){
  if(m_started)return;
  const QString home=QDir::homePath();
  const QString py=home+"/.local/share/rdk-aurora/venv/bin/python";
  const QString script=QCoreApplication::applicationDirPath()+"/voice/mous_listen.py";
  if(!QFile::exists(py)||!QFile::exists(script))return;
  m_started=true;
  QProcessEnvironment env=QProcessEnvironment::systemEnvironment();
  if(!env.contains("XDG_RUNTIME_DIR"))
   env.insert("XDG_RUNTIME_DIR",QString("/run/user/%1").arg(getuid()));
  if(!env.contains("PULSE_SERVER"))
   env.insert("PULSE_SERVER",QString("unix:/run/user/%1/pulse/native").arg(getuid()));
  voice.setProcessEnvironment(env);
  voice.setProcessChannelMode(QProcess::SeparateChannels);
  connect(&voice,&QProcess::readyReadStandardOutput,this,&Bridge::readVoice);
  voice.start(py,QStringList{script});
 }
 void readVoice(){
  vbuf+=voice.readAllStandardOutput();
  int nl;
  while((nl=vbuf.indexOf('\n'))>=0){
   QString line=QString::fromUtf8(vbuf.left(nl)).trimmed();
   vbuf.remove(0,nl+1);
   if(line=="READY"){m_ready=true;emit voiceReadyChanged();}
   else if(line.startsWith("LEVEL ")){
    bool ok=false;double v=line.mid(6).toDouble(&ok);
    if(ok&&qAbs(v-m_level)>0.005){m_level=v;emit micLevelChanged();}
   } else if(line.startsWith("PART ")){
    m_partial=line.mid(5);emit partialChanged();
   } else if(line.startsWith("TEXT ")){
    QString t=line.mid(5);
    m_partial.clear();emit partialChanged();
    m_state="executando";emit voiceStateChanged();
    emit heard(t);
    m_state="repouso";emit voiceStateChanged();
   } else if(line.startsWith("STATE ")){
    m_state=line.mid(6);emit voiceStateChanged();
   } else if(line.startsWith("ERROR ")){
    m_state="falha";emit voiceStateChanged();
   }
  }
 }
public:
 Bridge(){startVoice();}
 ~Bridge(){if(voice.state()!=QProcess::NotRunning){voice.write("QUIT\n");voice.waitForFinished(400);voice.kill();}}
 double micLevel()const{return m_level;}
 QString partial()const{return m_partial;}
 QString voiceState()const{return m_state;}
 bool voiceReady()const{return m_ready;}
 Q_INVOKABLE QString sample(){return call(0);}
 Q_INVOKABLE QString read(){return call(1);}
 Q_INVOKABLE bool save(QString s){return call(2,s)=="ok";}
 Q_INVOKABLE QUrl home(){return QUrl::fromLocalFile(QDir::homePath());}
 Q_INVOKABLE void listen(){
  startVoice();
  if(voice.state()==QProcess::Running&&m_ready){
   voice.write("ARM\n");
   m_state="ouvindo";emit voiceStateChanged();
  } else {
   m_state="falha";emit voiceStateChanged();
  }
 }
 Q_INVOKABLE void disarm(){
  if(voice.state()==QProcess::Running)voice.write("DISARM\n");
  m_state="repouso";emit voiceStateChanged();
 }
 Q_INVOKABLE bool voiceAvailable(){return m_ready;}
 Q_INVOKABLE void say(QString s){
  if(speech.state()==QProcess::NotRunning)
   speech.start("espeak-ng",QStringList{"-v","pt-br",s});
 }
signals:
 void heard(QString text);
 void micLevelChanged();
 void partialChanged();
 void voiceStateChanged();
 void voiceReadyChanged();
};
int main(int argc,char**argv){
 QGuiApplication app(argc,argv);
 QGuiApplication::setDesktopFileName("aurora");
 QIcon wi=QIcon::fromTheme("aurora");
 if(wi.isNull()) wi=QIcon(QCoreApplication::applicationDirPath()+"/assets/aurora-icon.png");
 qWarning()<<"window icon null?"<<wi.isNull()<<wi.availableSizes();
 app.setWindowIcon(wi);
 Bridge bridge;
 QQmlApplicationEngine engine;
 engine.rootContext()->setContextProperty("auroraBridge",&bridge);
 engine.load(QUrl::fromLocalFile(QCoreApplication::applicationDirPath()+"/qml/Main.qml"));
 if(engine.rootObjects().isEmpty())return 1;
 return app.exec();
}
#include "main.moc"
