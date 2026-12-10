#pragma once
#include <QObject>
#include <QString>
#include <QVariantMap>

class AuroraBridgeQt : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString mousNetworkStatus READ mousNetworkStatus NOTIFY stateChanged)
    Q_PROPERTY(QString mousPanel READ mousPanel NOTIFY stateChanged)
    Q_PROPERTY(bool mousPinnedRight READ mousPinnedRight NOTIFY stateChanged)
    Q_PROPERTY(QString mousState READ mousState NOTIFY stateChanged)
    Q_PROPERTY(double mousInputLevel READ mousInputLevel NOTIFY stateChanged)
    Q_PROPERTY(double mousOutputLevel READ mousOutputLevel NOTIFY stateChanged)
    Q_PROPERTY(QString mousDiagnostic READ mousDiagnostic NOTIFY stateChanged)
    Q_PROPERTY(QString activeDockItem READ activeDockItem NOTIFY stateChanged)
    Q_PROPERTY(QString autonomousState READ autonomousState NOTIFY stateChanged)
    Q_PROPERTY(QString serviceStatus READ serviceStatus NOTIFY stateChanged)
    Q_PROPERTY(QString serviceMessage READ serviceMessage NOTIFY stateChanged)
    Q_PROPERTY(bool reducedMotion READ reducedMotion NOTIFY stateChanged)
    Q_PROPERTY(QString networkStatus READ networkStatus NOTIFY stateChanged)
    Q_PROPERTY(bool bootOk READ bootOk NOTIFY stateChanged)
    Q_PROPERTY(QString kernelMessage READ kernelMessage NOTIFY stateChanged)
    Q_PROPERTY(int ipcPingCount READ ipcPingCount NOTIFY stateChanged)
    Q_PROPERTY(int ipcRecvCount READ ipcRecvCount NOTIFY stateChanged)
public:
    explicit AuroraBridgeQt(QObject* parent = nullptr);
    ~AuroraBridgeQt();
    QString mousNetworkStatus() const { return m_mousNetworkStatus; }
    QString mousPanel() const { return m_mousPanel; }
    bool mousPinnedRight() const { return m_mousPinnedRight; }
    QString mousState() const { return m_mousState; }
    double mousInputLevel() const { return m_mousInputLevel; }
    double mousOutputLevel() const { return m_mousOutputLevel; }
    QString mousDiagnostic() const { return m_mousDiagnostic; }
    QString activeDockItem() const;
    QString autonomousState() const;
    QString serviceStatus() const;
    QString serviceMessage() const;
    bool reducedMotion() const;
    QString networkStatus() const;
    bool bootOk() const;
    QString kernelMessage() const;
    int ipcPingCount() const;
    int ipcRecvCount() const;
    Q_INVOKABLE void sendCommand(const QString& cmdJson);
    Q_INVOKABLE void checkServices();
    Q_INVOKABLE void refreshKernelStatus();
    Q_INVOKABLE void updateKernelStatus(const QString& statusJson);
signals:
    void stateChanged();
private:
    void refreshState(const QString& json);
    void* m_core = nullptr;
    QString m_mousNetworkStatus = "Unknown";
    QString m_mousPanel = "None";
    bool m_mousPinnedRight = false;
    QString m_mousState = "Repouso";
    double m_mousInputLevel = 0.0;
    double m_mousOutputLevel = 0.0;
    QString m_mousDiagnostic;
    QString m_activeDockItem = "launcher";
    QString m_autonomousState = "Repouso";
    QString m_serviceStatus = "Unknown";
    QString m_serviceMessage;
    bool m_reducedMotion = false;
    QString m_networkStatus = "Unknown";
    bool m_bootOk = false;
    QString m_kernelMessage = "Sem inicialização";
    int m_ipcPingCount = 0;
    int m_ipcRecvCount = 0;
};
