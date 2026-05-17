# Module 10: Asynchronous Programming

## Tutorial 2: Broadcast Chat

### Screenshot(s) from "Experiment 2.1: Original code, and how it runs" commit

![M10-Tutorial2-Image1-OneServerThreeClients.png](M10-Tutorial2-Image1-OneServerThreeClients.png)
Note: Upper left window = server, other windows = clients

Executing the broadcast chat architecture shows how an asynchronous event select loop manages multiplexed network communication over a single execution thread pool. 
When launching the server binary, it binds a non-blocking TCP socket listener to port 2000 and continuously poles for connection handshakes within an infinite loop. 
The moment a client instance executes its initialization connection, the server upgrades the raw stream into a WebSocket format and offloads it to a lightweight Tokio task wrapper via tokio::spawn. 
Inside both the client and server binaries, the execution flow depends on the tokio::select! macro which monitors multiple asynchronous message futures simultaneously without blocking user input or incoming packet processing. 
When a user enters text into a client terminal, the stdin branch processes the text line and transmits it to the server where the receiving handle intercepts the frame and copies it into a central broadcast channel. 
This channel instantly distributes the text down to all subscribed client receiving branches which process the inbound text futures concurrently and render the chat history in real-time across all active terminal windows.
