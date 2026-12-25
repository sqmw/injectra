"""One bounded JSON request. Host implementation lives in the embedded route module."""
import json
import sys
import time
from pathlib import Path

import frida

from connection import Connection
from deadline import deadline
from errors import BridgeError
from route import Route
from rpc_io import err_response, ok_response, run_cli
from session_store import read_session


def run(request):
    connection = None
    route = None
    response = None
    stage = "controller-input"
    started = time.monotonic()

    def report_stage(value):
        nonlocal stage
        stage = value
        print(
            json.dumps({"stage": value, "elapsed": round(time.monotonic() - started, 3)}),
            file=sys.stderr,
            flush=True,
        )

    try:
        if request.get("schema") != 1 or request.get("operation") not in ("targets", "evaluate"):
            raise BridgeError("invalid_input", "Invalid bridge request")
        with deadline(15):
            state = read_session(request["session"])
            Route.validate_binding(state)
            connection = Connection(state, report_stage=report_stage)
            route = Route(connection, connection.state, Path(__file__).parent)
            report_stage("host-preparation")
            route.open()
            report_stage("operation-" + request["operation"])
            response = ok_response(route.request(request))
    except frida.OperationCancelledError:
        response = err_response(
            "timeout",
            "Unknown" if route and route.submitted else "NotExecuted",
            "Frida operation deadline during " + stage + "; no automatic replay",
        )
    except BridgeError as error:
        response = err_response(error.kind, error.certainty, str(error))
    except Exception as error:
        response = err_response(
            "connection",
            "Unknown" if route and route.submitted else "NotExecuted",
            type(error).__name__ + ": " + str(error),
        )
    finally:
        try:
            with deadline(5):
                if route is not None:
                    route.close()
                if connection is not None:
                    connection.detach()
        except Exception as error:
            # Never force-unload a script whose native callbacks were not acknowledged closed.
            response = err_response(
                "connection",
                "Unknown",
                "Native cleanup unconfirmed; do not replay. " + str(error),
            )
    return response


if __name__ == "__main__":
    run_cli(sys.argv, run)
