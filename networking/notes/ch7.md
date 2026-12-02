# Chapter 7 - Wireless Networks

---

- More devices connect to the internet via wireless networks than wired networks.
- Wireless networks use radio waves to transmit data between devices and access points.
- Wireless networks are more flexible and convenient than wired networks, but they can be more susceptible to interference and security risks.
- Common wireless network standards include Wi-Fi (IEEE 802.11) and Bluetooth (IEEE 802.15.1).

### Infrastructure Mode
- In infrastructure mode, wireless devices communicate with each other through an access point (AP).
- The AP acts as a central hub, managing network traffic and providing connectivity to the wired network.
- This mode is commonly used in home and enterprise Wi-Fi networks. 

### Ad Hoc Mode
- In ad hoc mode, wireless devices communicate directly with each other without an access point.
- This mode is typically used for temporary networks or peer-to-peer connections.
- Ad hoc networks are less common than infrastructure networks and may have limited range and scalability.

### Fading
- The inverse square law applies to wireless signals, meaning that the signal strength decreases proportionally to the square of the distance from the transmitter.
- Fading refers to the variation in signal strength over time or space due to factors such as multipath propagation, obstacles, and interference.
- There are different types of fading, including fast fading (rapid fluctuations over short distances or time intervals) and slow fading (gradual changes over longer distances or time intervals).
- Fading can significantly impact the performance and reliability of wireless networks, making it important to consider in network design and deployment.

### Multipath Propagation
- Multipath propagation occurs when wireless signals take multiple paths to reach the receiver due to reflection, diffraction, and scattering.
- The multiple signal paths can cause constructive or destructive interference, leading to signal fading and fluctuations in signal strength.
- Multipath propagation is a common phenomenon in wireless networks, especially in urban environments with many obstacles.
- Techniques such as diversity reception, equalization, and MIMO (Multiple Input Multiple Output) are used to mitigate the effects of multipath propagation.

### SNR - Signal-to-Noise Ratio
- SNR is a measure of the strength of the desired signal relative to the background noise in a wireless communication system.
- A higher SNR indicates a cleaner and more reliable signal, while a lower SNR indicates more noise and potential for errors.
- SNR is typically expressed in decibels (dB) and is an important factor in determining the quality and performance of wireless networks.
- Techniques such as error correction, signal processing, and antenna design are used to improve SNR in wireless systems.

### BER - Bit Error Rate
- BER is a measure of the number of bit errors that occur in a transmitted data stream relative to the total number of bits sent.
- A lower BER indicates a more reliable communication link, while a higher BER indicates more errors and potential data corruption.
- BER is influenced by factors such as SNR, fading, interference, and the quality of the communication system.
- Techniques such as error detection and correction, modulation schemes, and signal processing are used to minimize BER in wireless networks.

---

### Code Division Multiple Access (CDMA)
- CDMA is a wireless communication technique that allows multiple users to share the same frequency band simultaneously by assigning unique codes to each user.
- Each user's signal is spread over a wide frequency spectrum using a unique spreading code, which allows the receiver to distinguish between different users' signals.
- CDMA provides benefits such as increased capacity, resistance to interference and multipath fading, and improved security.
- CDMA is widely used in cellular networks, including 3G mobile communication systems.

### Wifi LAN architecture
- Wireless host communicates with base station
    - Base station = access point
- Basic Service Set (aka Cell) in infrastructure mode contains:
    - Wireless hosts
    - Access point: base station
    - Ad hoc mode: hosts only

### Association
- Association is the process by which a wireless host connects to an access point in a Wi-Fi network.
- During association, the host and access point exchange information to establish a communication link.
- Association allows the access point to manage the host's connectivity, including authentication, IP address assignment, and data forwarding.
- A host must be associated with an access point to access the network and communicate with other devices.