# S-0007 implementation

Follow D-0003 and the OfficeCLI study. Dispatch the same parsed enum
to a generic result sink. Capture JSON directly in memory. Keep
the transport on its own runtime and execute filesystem work in a
blocking worker. Extend the sink for image output when render ships.
