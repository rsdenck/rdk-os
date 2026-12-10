#include <QFileInfo>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QImage>
#include <QQuickWindow>
#include <QTimer>
#include <QDebug>
#include "../bridge/AuroraBridgeQt.h"

int main(int argc, char *argv[]) {
    QGuiApplication app(argc, argv);
    AuroraBridgeQt bridge;
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("auroraBridge", &bridge);
    const QString installedQml = QFileInfo(QCoreApplication::applicationDirPath()
        + "/../share/rdk-aurora/qml/MainBridge.qml").canonicalFilePath();
    const QUrl url = QUrl::fromLocalFile(installedQml.isEmpty()
        ? QString::fromUtf8(AURORA_QML_PATH)
        : installedQml);
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreated, &app,
        [url](QObject *obj, const QUrl &objUrl) {
            if (!obj && url == objUrl) QCoreApplication::exit(-1);
        }, Qt::QueuedConnection);
    engine.load(url);
    if (engine.rootObjects().isEmpty()) return -1;

    if (qEnvironmentVariableIsSet("AURORA_HEADLESS_PROOF")) {
        qInfo().noquote() << "AURORA_PROOF_QML=" << url.toLocalFile();
        auto *window = qobject_cast<QQuickWindow *>(engine.rootObjects().constFirst());
        if (!window) return 1;

        QTimer::singleShot(0, window, [window, &bridge]() {
            if (!QMetaObject::invokeMethod(window, "checkServices")) {
                QCoreApplication::exit(1);
                return;
            }
            qInfo().noquote() << "AURORA_PROOF_STATUS=" << bridge.serviceStatus();
            qInfo().noquote() << "AURORA_PROOF_MESSAGE=" << bridge.serviceMessage();
            qInfo().noquote() << "AURORA_PROOF_AUTONOMOUS=" << bridge.autonomousState();

            qInfo().noquote() << "AURORA_OVERVIEW_BOOT=" << window->property("overviewBootText").toString();
            qInfo().noquote() << "AURORA_OVERVIEW_IPC=" << window->property("overviewIpcText").toString();
            qInfo().noquote() << "AURORA_OVERVIEW_NETWORK=" << window->property("overviewNetworkText").toString();
            qInfo().noquote() << "AURORA_MOUS_MESSAGE=" << window->property("mousServiceText").toString();
            const QString screenshot = qEnvironmentVariable("AURORA_PROOF_SCREENSHOT");
            if (screenshot.isEmpty()) {
                QCoreApplication::exit(0);
                return;
            }

            QTimer::singleShot(150, window, [window, screenshot]() {
                const bool saved = window->grabWindow().save(screenshot);
                if (!saved) qCritical() << "Não foi possível salvar" << screenshot;
                QCoreApplication::exit(saved ? 0 : 1);
            });
        });
    }
    return app.exec();
}
