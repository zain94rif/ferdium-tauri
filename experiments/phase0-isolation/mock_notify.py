#!/usr/bin/env python3
"""Server org.freedesktop.Notifications tiruan untuk menangkap notifikasi native."""
import sys

from gi.repository import Gio, GLib

XML = """<node>
<interface name="org.freedesktop.Notifications">
 <method name="Notify">
  <arg type="s" name="app_name"/><arg type="u" name="replaces_id"/>
  <arg type="s" name="app_icon"/><arg type="s" name="summary"/>
  <arg type="s" name="body"/><arg type="as" name="actions"/>
  <arg type="a{sv}" name="hints"/><arg type="i" name="expire_timeout"/>
  <arg type="u" name="id" direction="out"/>
 </method>
 <method name="GetCapabilities"><arg type="as" direction="out"/></method>
 <method name="GetServerInformation">
  <arg type="s" direction="out"/><arg type="s" direction="out"/>
  <arg type="s" direction="out"/><arg type="s" direction="out"/>
 </method>
 <method name="CloseNotification"><arg type="u"/></method>
</interface></node>"""


def main():
    node = Gio.DBusNodeInfo.new_for_xml(XML)
    conn = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    counter = [0]

    def on_call(_conn, _sender, _path, _iface, method, params, invocation):
        if method == "Notify":
            payload = params.unpack()
            body = payload[4].replace("\n", " ")[:120]
            print(f"NOTIFY {payload[3]} | {body}", flush=True)
            counter[0] += 1
            invocation.return_value(GLib.Variant("(u)", (counter[0],)))
        elif method == "GetCapabilities":
            invocation.return_value(GLib.Variant("(as)", (["body"],)))
        elif method == "GetServerInformation":
            invocation.return_value(
                GLib.Variant("(ssss)", ("phase0-mock", "1.0", "phase0", "1.2"))
            )
        else:
            invocation.return_value(None)

    conn.register_object(
        "/org/freedesktop/Notifications",
        node.interfaces[0],
        on_call,
        None,
        None,
    )
    Gio.bus_own_name_on_connection(
        conn,
        "org.freedesktop.Notifications",
        Gio.BusNameOwnerFlags.NONE,
        None,
        None,
    )
    print("READY", flush=True)
    GLib.MainLoop().run()


if __name__ == "__main__":
    sys.exit(main())
