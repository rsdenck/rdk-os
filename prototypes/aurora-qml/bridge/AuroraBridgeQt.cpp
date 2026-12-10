#include "AuroraBridgeQt.h"
#include "aurora_bridge.h"
#include <QJsonDocument>
#include <QJsonObject>

AuroraBridgeQt::AuroraBridgeQt(QObject* parent) : QObject(parent) {
    m_core = aurora_core_new();
    // Sincroniza estado inicial do kernel/serviços a partir de contratos de arquivo quando disponíveis.
    refreshKernelStatus();
}

AuroraBridgeQt::~AuroraBridgeQt() {
    if (m_core) aurora_core_free(m_core);
}

QString AuroraBridgeQt::activeDockItem() const { return m_activeDockItem; }
QString AuroraBridgeQt::autonomousState() const { return m_autonomousState; }
QString AuroraBridgeQt::serviceStatus() const { return m_serviceStatus; }
QString AuroraBridgeQt::serviceMessage() const { return m_serviceMessage; }
bool AuroraBridgeQt::reducedMotion() const { return m_reducedMotion; }
QString AuroraBridgeQt::networkStatus() const { return m_networkStatus; }
bool AuroraBridgeQt::bootOk() const { return m_bootOk; }
QString AuroraBridgeQt::kernelMessage() const { return m_kernelMessage; }
int AuroraBridgeQt::ipcPingCount() const { return m_ipcPingCount; }
int AuroraBridgeQt::ipcRecvCount() const { return m_ipcRecvCount; }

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

void AuroraBridgeQt::refreshKernelStatus() {
    char* out = nullptr;
    int rc = aurora_core_refresh_kernel_status(m_core, &out);
    if (rc == 0 && out) {
        refreshState(QString::fromUtf8(out));
        aurora_string_free(out);
    }
}

void AuroraBridgeQt::refreshState(const QString& json) {
    auto doc = QJsonDocument::fromJson(json.toUtf8());
    auto obj = doc.object();
    auto state = obj.contains("state") ? obj.value("state").toObject() : obj;
    const auto mous = state.value("mous").toObject();
    if (!mous.isEmpty()) {
        m_mousState = mous.value("state").toString();
        m_mousNetworkStatus = mous.value("network_status").toString("Unknown");
        m_mousPanel = mous.value("panel").toString("None");
        m_mousPinnedRight = mous.value("pinned_right").toBool();
        m_mousInputLevel = mous.value("input_level").toDouble();
        m_mousOutputLevel = mous.value("output_level").toDouble();
        m_mousDiagnostic = mous.value("diagnostic").toString();
    }
    m_activeDockItem = state.value("active_dock_item").toString(m_activeDockItem);
    m_autonomousState = state.value("autonomous").toString(m_autonomousState);
    // service_status may be string or object enum from serde
    auto ss = state.value("service_status");
    if (ss.isString()) m_serviceStatus = ss.toString();
    else if (ss.isObject()) {
        auto o = ss.toObject();
        if (o.contains("Unavailable")) m_serviceStatus = "Unavailable";
        else m_serviceStatus = o.keys().isEmpty() ? "Unknown" : o.keys().first();
    } else {
        m_serviceStatus = "Unknown";
    }
    m_serviceMessage = state.value("service_message").toString(m_serviceMessage);
    m_reducedMotion = state.value("reduced_motion").toBool(m_reducedMotion);
    m_networkStatus = state.value("network_status").toString("Unknown");
    m_bootOk = state.value("boot_ok").toBool(m_bootOk);
    m_kernelMessage = state.value("kernel_message").toString(m_kernelMessage);
    m_ipcPingCount = state.value("ipc_ping_count").toInt(m_ipcPingCount);
    m_ipcRecvCount = state.value("ipc_recv_count").toInt(m_ipcRecvCount);
    emit stateChanged();
}

void AuroraBridgeQt::updateKernelStatus(const QString& statusJson) {
    // Receber status do kernel via comando JSON
    refreshState(statusJson);
}
