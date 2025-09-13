const socket = io('http://localhost:3000');

const status = document.getElementById("status");
const log = document.getElementById("log");
const pinModal = document.getElementById("pinModal");

function logEvent(message) {
  const timestamp = new Date().toLocaleTimeString();
  const entry = document.createElement("div");
  entry.className = "log-entry";
  entry.textContent = `[${timestamp}] ${message}`;
  log.appendChild(entry);
  log.scrollTop = log.scrollHeight;
}

function sendDecision(approve) {
  const message = approve ? "Unlock command sent." : "Access denied.";
  status.textContent = message;
  logEvent(message);

  // Send command to Pico via serial
  socket.emit("command", approve ? "unlock" : "deny");
}

function contactSecurity() {
  const confirmed = confirm("Are you sure you want to contact security?");
  if (confirmed) {
    status.textContent = "Security contacted.";
    logEvent("Security services contacted.");

    // Send emergency command to Pico
    socket.emit("command", "emergency");
  }
}

function openPinModal() {
  pinModal.style.display = "flex";
}

function closePinModal() {
  pinModal.style.display = "none";
}

function validatePin() {
  const pin = document.getElementById("pinInput").value;
  if (pin === "1234") {
    closePinModal();
    sendDecision(true);
  } else {
    alert("Incorrect PIN.");
    logEvent("Failed unlock attempt with incorrect PIN.");
  }
}

// Optional: Simulate status polling (can be expanded later)
setInterval(() => {
  socket.emit("command", "status");
  logEvent("Requested system status.");
}, 10000);
