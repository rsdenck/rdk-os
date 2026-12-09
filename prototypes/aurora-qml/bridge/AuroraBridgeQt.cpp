#include "AuroraBridgeQt.h"
#include "aurora_bridge.h"
#include <QJsonDocument>
#include <QJsonObject>

AuroraBridgeQt::AuroraBridgeQt(QObject* parent) : QObject(parent) {
    m_core = aurora_core_new();
}

AuroraBridgeQt::~AuroraBridgeQt() {
    if (m_core) aurora_core_free(m_core);
}

QString AuroraBridgeQt::activeDockItem() const { return m_activeDockItem; }
QString AuroraBridgeQt::autonomousState() const { return m_autonomousState; }
QString AuroraBridgeQt::serviceStatus() const { return m_serviceStatus; }
QString AuroraBridgeQt::serviceMessage() const { return m_serviceMessage; }
bool AuroraBridgeQt::launcherReflexRunning() const { return m_launcherReflexRunning; }

void AuroraBridgeQt::sendCommand(const QString& cmdJson) {
    char* out = nullptr;
    int rc = aurora_core_apply_json(m_core, cmdJson.toUtf8().constData(), &out);
    if (rc == 0 && out) {
        refreshState(QString::fromUtf8(out));
        aurora_string_free(out);
    }
}

void AuroraBridgeQt::checkServices() {
    // Fluxo completo: CheckServices -> Rust -> service.status real ou DEMO fallback.
    char* out = nullptr;
    int rc = aurora_core_check_services(m_core, &out);
    if (rc == 0 && out) {
        refreshState(QString::fromUtf8(out));
        aurora_string_free(out);
    }
}

void AuroraBridgeQt::refreshState(const QString& json) {
    auto doc = QJsonDocument::fromJson(json.toUtf8());
    auto state = doc.object().value("state").toObject();
    m_activeDockItem = state.value("active_dock_item").toString(m_activeDockItem);
    m_autonomousState = state.value("autonomous").toString(m_autonomousState);
    m_serviceStatus = state.value("service_status").toString(m_serviceStatus);
    m_serviceMessage = state.value("service_message").toString(m_serviceMessage);
    m_launcherReflexRunning = state.value("launcher_reflex_running").toBool(false);
    emit stateChanged();
}
