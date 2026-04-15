#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Env, String, Vec, Symbol
};

#[contracttype]
#[derive(Clone, Debug)]
pub struct Habit {
    id: u64,
    name: String,
    description: String,
    total_done: u32,   // berapa kali dilakukan
    streak: u32,       // streak kebiasaan
}

const HABIT_DATA: Symbol = symbol_short!("HABITDAT");
const HABIT_COUNT: Symbol = symbol_short!("HABITCNT");

#[contract]
pub struct HabitTrackerContract;

#[contractimpl]
impl HabitTrackerContract {

    pub fn get_habits(env: Env) -> Vec<Habit> {
        env.storage()
            .instance()
            .get(&HABIT_DATA)
            .unwrap_or(Vec::new(&env))
    }

    pub fn create_habit(env: Env, name: String, description: String) -> String {

        if name.len() == 0 {
            return String::from_str(&env, "Habit name cannot be empty");
        }

        let mut habits: Vec<Habit> =
            env.storage().instance().get(&HABIT_DATA).unwrap_or(Vec::new(&env));

        let mut count: u64 =
            env.storage().instance().get(&HABIT_COUNT).unwrap_or(0);

        count += 1;

        let habit = Habit {
            id: count,
            name,
            description,
            total_done: 0,
            streak: 0,
        };

        habits.push_back(habit);

        env.storage().instance().set(&HABIT_DATA, &habits);
        env.storage().instance().set(&HABIT_COUNT, &count);

        String::from_str(&env, "Habit created successfully")
    }

    pub fn complete_habit(env: Env, id: u64) -> String {

        let mut habits: Vec<Habit> =
            env.storage().instance().get(&HABIT_DATA).unwrap_or(Vec::new(&env));

        for i in 0..habits.len() {
            if let Some(mut habit) = habits.get(i) {
                if habit.id == id {
                    habit.total_done += 1;
                    habit.streak += 1;

                    habits.set(i, habit);
                    env.storage().instance().set(&HABIT_DATA, &habits);

                    return String::from_str(&env, "Habit completed!");
                }
            }
        }

        String::from_str(&env, "Habit not found")
    }

    pub fn reset_streak(env: Env, id: u64) -> String {

        let mut habits: Vec<Habit> =
            env.storage().instance().get(&HABIT_DATA).unwrap_or(Vec::new(&env));

        for i in 0..habits.len() {
            if let Some(mut habit) = habits.get(i) {
                if habit.id == id {
                    habit.streak = 0;

                    habits.set(i, habit);
                    env.storage().instance().set(&HABIT_DATA, &habits);

                    return String::from_str(&env, "Streak reset");
                }
            }
        }

        String::from_str(&env, "Habit not found")
    }
    pub fn update_habit(env: Env, id: u64, name: String, description: String) -> String {

        let mut habits: Vec<Habit> =
            env.storage().instance().get(&HABIT_DATA).unwrap_or(Vec::new(&env));

        for i in 0..habits.len() {
            if let Some(mut habit) = habits.get(i) {
                if habit.id == id {

                    if name.len() > 0 {
                        habit.name = name;
                    }

                    if description.len() > 0 {
                        habit.description = description;
                    }

                    habits.set(i, habit);
                    env.storage().instance().set(&HABIT_DATA, &habits);

                    return String::from_str(&env, "Habit updated");
                }
            }
        }

        String::from_str(&env, "Habit not found")
    }

    pub fn delete_habit(env: Env, id: u64) -> String {

        let mut habits: Vec<Habit> =
            env.storage().instance().get(&HABIT_DATA).unwrap_or(Vec::new(&env));

        for i in 0..habits.len() {
            if let Some(habit) = habits.get(i) {
                if habit.id == id {
                    habits.remove(i);

                    env.storage().instance().set(&HABIT_DATA, &habits);

                    return String::from_str(&env, "Habit deleted");
                }
            }
        }

        String::from_str(&env, "Habit not found")
    }
}