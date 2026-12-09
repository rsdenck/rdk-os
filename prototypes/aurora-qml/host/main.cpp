#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickWindow>
#include <QTimer>
#include <QDebug>
#include "../bridge/AuroraBridgeQt.h"

int main(int argc, char *argv[]) {
    QGuiApplication app(argc, argv);
    AuroraBridgeQt bridge;
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("auroraBridge", &bridge);
    const QUrl url = QUrl::fromLocalFile(QString::fromUtf8(AURORA_QML_PATH));
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreated, &app,
        [url](QObject *obj, const QUrl &objUrl) {
            if (!obj && url == objUrl) QCoreApplication::exit(-1);
        }, Qt::QueuedConnection);
    engine.load(url);
    if (engine.rootObjects().isEmpty()) return -1;

    // Headless proof mode: trigger checkServices after load, then print state and quit.
    if (qEnvironmentVariableIsSet("AURORA_HEADLESS_PROOF")) {
        QTimer::singleShot(1500, [&]() {
            bridge.checkServices();
            QTimer::singleShot(500, [&]() {
                qInfo().noquote() << "AURORA_PROOF_STATUS=" << bridge.serviceStatus();
                qInfo().noquote() << "AURORA_PROOF_MESSAGE=" << bridge.serviceMessage();
                qInfo().noquote() << "AURORA_PROOF_AUTONOMOUS=" << bridge.autonomousState();
                QCoreApplication::exit(0);
            });
        });
    }
    return app.exec();
}
