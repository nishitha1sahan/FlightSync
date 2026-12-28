# User guide

**Host:** Host Session, enter your name, choose the aircraft, keep Direct, press Host Session. Allow it through the firewall. If UPnP does not work, forward UDP 25071 (or your port). Give joiners your IP address and port.

Direct sessions have **no password or encryption**. Share the address only with people you trust.

**Join:** load the same aircraft, choose Join Session, enter your name, the host's address and port. The status goes Connecting, Synchronizing, then Active. The host sends the aircraft definition.

**Flight controls:** one pilot has them. "Take Control" takes them; "Give Control" next to a pilot hands them over. There is no request-and-accept step. Cockpit switches can be used by everyone who is not an observer.

**Observers** receive but do not send. The host can make pilots observers; Instructor mode does it for every joiner. A joined pilot can choose Go Observer and then needs the host to allow flying again.

**Changing aircraft:** disconnect, choose the new definition and connect again. The app warns you if it notices the change.

**Settings** are saved in `config.json` next to the program and are locked during a session.

**Aircraft Compatibility** lists the installed definitions. No aircraft has been tested by this project.
