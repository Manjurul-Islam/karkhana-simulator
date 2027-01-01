// Node 24 or newer. Print simulated alarms for ten messages.
const socket = new WebSocket('ws://127.0.0.1:8986/ws');
let count = 0;
socket.onmessage = ({ data }) => {
  const { time_s, machines } = JSON.parse(data);
  console.log(time_s, machines.filter(m => m.alarm).map(m => [m.id, m.alarm]));
  if (++count === 10) socket.close();
};
socket.onerror = () => { console.error('Start the simulator on port 8986 first.'); process.exitCode = 1; };
