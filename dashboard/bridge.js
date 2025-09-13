const express = require('express');
const http = require('http');
const { Server } = require('socket.io');
const { SerialPort } = require('serialport');

const app = express();
const server = http.createServer(app);
const io = new Server(server, {
  cors: {
    origin: "http://localhost:8080",
    methods: ["GET", "POST"]
  }
});


// Replace with your actual Pico COM port
const picoPort = new SerialPort({
  path: 'COM3', // ← update this!
  baudRate: 115200,
});

//app.use(express.static(__dirname)); // serve index.html and server.js
app.use(express.static(__dirname + '/public'));


io.on('connection', (socket) => {
  console.log('Browser connected');

  socket.on('command', (cmd) => {
    console.log('Received command:', cmd);
    picoPort.write(cmd + '\n');
  });

  picoPort.on('data', (data) => {
    const response = data.toString().trim();
    socket.emit('response', response);
  });
});

server.listen(3000, () => {
  console.log('Server running at http://localhost:3000');
});
