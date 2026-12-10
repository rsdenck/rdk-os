#pragma once
#include <QObject>
#include <QString>
#include <QVariantMap>

class AuroraBridgeQt : public QObject {
    Q_OBJECT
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
