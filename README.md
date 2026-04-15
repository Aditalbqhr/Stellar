# 🧠 Habit Tracker DApp (Soroban Smart Contract)

## 📌 Description

Habit Tracker DApp is a decentralized application built using the Soroban smart contract platform on the Stellar blockchain. This application allows users to create, manage, and track their daily habits in a secure and transparent way.

Unlike traditional applications that rely on centralized databases, all habit data in this application is stored on-chain, ensuring immutability, transparency, and reliability.

---

## 🎯 Purpose

The purpose of this application is to help users build positive habits such as studying, exercising, reading, or coding by tracking their consistency and progress over time.

---

## 🚀 Features

* ➕ Create new habit
* 📋 View all habits
* ✅ Mark habit as completed
* 🔄 Reset streak
* ✏️ Update habit (name & description)
* ❌ Delete habit
* 🔢 Auto-increment ID system
* 📊 Track total completions and streaks

---

## 🧠 Data Structure

Each habit contains the following fields:

* **id** → Unique identifier
* **name** → Habit name
* **description** → Habit description
* **total_done** → Total times the habit has been completed
* **streak** → Number of consecutive completions

---

## ⚙️ Smart Contract Functions

### 1. `create_habit(name, description)`

Creates a new habit with default values:

* `total_done = 0`
* `streak = 0`

---

### 2. `get_habits()`

Returns all stored habits from the blockchain.

---

### 3. `complete_habit(id)`

Marks a habit as completed:

* Increases `total_done`
* Increases `streak`

---

### 4. `reset_streak(id)`

Resets the streak of a habit to 0.

---

### 5. `update_habit(id, name, description)`

Updates habit information:

* Modify name and/or description

---

### 6. `delete_habit(id)`

Deletes a habit from storage.

---

## 🔄 CRUD Implementation

| Operation | Function                                         |
| --------- | ------------------------------------------------ |
| Create    | `create_habit`                                   |
| Read      | `get_habits`                                     |
| Update    | `update_habit`, `complete_habit`, `reset_streak` |
| Delete    | `delete_habit`                                   |

---

## 🧠 Technology Stack

* **Language**: Rust
* **Framework**: Soroban SDK
* **Blockchain**: Stellar (Testnet)

---

## 📦 Smart Contract ID

```
CANDWCCGUAYDXTRBPPM6EQHOOIWABGEOHOSZ6HVUXYXWQ6J4ALT2X5VN
```

---

## 📸 Screenshot

```
Create Habit
<img width="1496" height="744" alt="image" src="https://github.com/user-attachments/assets/36242f80-e468-4229-a701-71eabfea09f5" />

Get Habit




```

---

## ⚙️ How to Use

1. Deploy the smart contract to Soroban Testnet
2. Call `create_habit` to add a new habit
3. Use `complete_habit` daily to track progress
4. View all habits using `get_habits`
5. Update or delete habits as needed

---

## 💡 Example Use Case

A user wants to build a habit of studying every day:

* Creates a habit called "Study Rust"
* Marks it as completed daily
* Tracks streak and progress over time

---

## 🔐 Advantages

* ✅ Decentralized (no central server)
* ✅ Secure and tamper-resistant
* ✅ Transparent data storage
* ✅ Suitable for productivity tracking

---

## 👨‍💻 Author

* Name: Muhammad Adit Al-Buqhari
* Project: Habit Tracker Smart Contract

---

## 📜 License

This project is created for educational purposes.
