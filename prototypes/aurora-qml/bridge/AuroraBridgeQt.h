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
    Q_PROPERTY(bool launcherReflexRunning READ launcherReflexRunning NOTIFY stateChanged)
public:
    explicit AuroraBridgeQt(QObject* parent = nullptr);
    ~AuroraBridgeQt();
    QString activeDockItem() const;
    QString autonomousState() const;
    QString serviceStatus() const;
    QString serviceMessage() const;
    bool launcherReflexRunning() const;
    Q_INVOKABLE void sendCommand(const QString& cmdJson);
    Q_INVOKABLE void checkServices();
signals:
    void stateChanged();
private:
    void refreshState(const QString& json);
    void* m_core = nullptr;
    QString m_activeDockItem = "launcher";
    QString m_autonomousState = "Repouso";
    QString m_serviceStatus = "Unknown";
    QString m_serviceMessage;
    bool m_launcherReflexRunning = false;
};
