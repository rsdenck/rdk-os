#include <QFileInfo>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QImage>
#include <QQuickItem>
#include <QRectF>
#include <QQuickWindow>
#include <memory>
#include <QTimer>
#include <QDebug>
#include "../bridge/AuroraBridgeQt.h"

static void runMousProof(QQuickWindow *window, AuroraBridgeQt &bridge) {
    auto *focus = window->property("serviceFocusTarget").value<QQuickItem *>();
    if (!focus || window->property("mousVisible").toBool()) {
        QCoreApplication::exit(1);
        return;
    }

    focus->forceActiveFocus(Qt::OtherFocusReason);
    if (window->activeFocusItem() != focus) {
        QCoreApplication::exit(1);
        return;
    }

    const auto previous = std::make_shared<QString>();
    QObject::connect(&bridge, &AuroraBridgeQt::stateChanged, window, [window, &bridge, previous]() {
        const QString state = bridge.mousState();
        if (state == *previous) return;
        *previous = state;
        qInfo().noquote() << "AURORA_MOUS_STATE=" << state;
        if (state != "Falando" || bridge.mousPanel() == "None") return;

        const QString panel = bridge.mousPanel();
        const bool pinned = bridge.mousPinnedRight();
        QTimer::singleShot(490, window, [window, panel, pinned]() {
            const QRectF orb = window->property("voiceOrbBounds").toRectF();
            const QRectF target = window->property("voicePanelBounds").toRectF();
            const qreal width = window->property("voiceWidth").toReal();
            const qreal bottom = window->property("voiceBottom").toReal();
            const qreal margin = window->property("voiceMargin").toReal();
            const bool inside = orb.left() >= 0 && orb.top() >= 0
                && orb.right() <= width && orb.bottom() <= bottom;
            const bool beside = pinned
                ? qAbs(orb.right() - (width - margin)) < 1.0
                    && qAbs(orb.bottom() - (bottom - margin)) < 1.0
                : orb.right() <= target.left();
            if (!window->property("mousVisible").toBool()
                || !window->property("voicePanelVisible").toBool()
                || !inside || !beside || orb.intersects(target)) {
                QCoreApplication::exit(1);
                return;
            }

            qInfo().noquote() << "AURORA_MOUS_PLACEMENT=" << panel << pinned;
            if (panel == "Performance" && !pinned && !window->property("mousProofCaptured").toBool()) {
                const QString path = qEnvironmentVariable("AURORA_MOUS_SCREENSHOT");
                if (!path.isEmpty() && !window->grabWindow().save(path)) {
                    QCoreApplication::exit(1);
                    return;
                }
                window->setProperty("mousProofCaptured", true);
            }
        });
    });

    if (!QMetaObject::invokeMethod(window, "activateMous")) {
        QCoreApplication::exit(1);
        return;
    }
    const int proofDuration = qEnvironmentVariableIsSet("RDK_MOUS_TRANSCRIBER") ? 7300 : 3300;
    QTimer::singleShot(proofDuration, window, [window, &bridge, focus]() {
        bridge.sendCommand(R"({"Mous":"Cancel"})");
        QTimer::singleShot(250, window, [window, focus]() {
            const bool hidden = !window->property("mousVisible").toBool();
            const bool focusKept = window->activeFocusItem() == focus;
            qInfo().noquote() << "AURORA_MOUS_FOCUS_KEPT=" << focusKept;
            QCoreApplication::exit(hidden && focusKept ? 0 : 1);
        });
    });
}

int main(int argc, char *argv[]) {
    QGuiApplication app(argc, argv);
    AuroraBridgeQt bridge;
    if (qEnvironmentVariableIntValue("AURORA_REDUCED_MOTION") == 1)
        bridge.sendCommand(R"({"SetReducedMotion":true})");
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

    if (qEnvironmentVariableIsSet("AURORA_MOUS_PROOF")) {
        auto *window = qobject_cast<QQuickWindow *>(engine.rootObjects().constFirst());
        if (!window) return 1;
        if (qEnvironmentVariableIntValue("AURORA_MOUS_PROOF_NARROW") == 1)
            window->resize(800, 580);
        window->requestActivate();
        QTimer::singleShot(100, window, [window, &bridge]() { runMousProof(window, bridge); });
        return app.exec();
    }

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

            qInfo().noquote() << "AURORA_WALLPAPER_READY=" << window->property("wallpaperReady").toBool();
            qInfo().noquote() << "AURORA_OVERVIEW_BOOT=" << window->property("overviewBootText").toString();
            qInfo().noquote() << "AURORA_OVERVIEW_IPC=" << window->property("overviewIpcText").toString();
            qInfo().noquote() << "AURORA_OVERVIEW_NETWORK=" << window->property("overviewNetworkText").toString();
            qInfo().noquote() << "AURORA_SERVICE_MESSAGE=" << window->property("overviewServiceText").toString();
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
