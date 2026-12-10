use std::{collections::VecDeque, fmt::Display};

use crate::{task::task_like::TaskLike, types::Time};

#[derive(Default)]
pub struct TaskContainer<T> {
    tasks: VecDeque<T>,
}

impl<'a, T> IntoIterator for &'a TaskContainer<T> {
    type Item = &'a T;
    type IntoIter = std::collections::vec_deque::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.tasks.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut TaskContainer<T> {
    type Item = &'a mut T;
    type IntoIter = std::collections::vec_deque::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.tasks.iter_mut()
    }
}

impl<T> FromIterator<T> for TaskContainer<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self {
            tasks: iter.into_iter().collect(),
        }
    }
}

impl<T: TaskLike + Display> Display for TaskContainer<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_empty() {
            return write!(f, "No tasks!");
        }
        self.into_iter().try_for_each(|task| write!(f, "{task}"))
    }
}

impl<T: TaskLike> TaskContainer<T> {
    pub fn update_queue_times(&mut self, dt: Time) {
        for item in self.tasks.iter_mut().skip(1) {
            item.task_mut().queue_time += dt;
        }
    }

    pub fn summarised_serve_time(&self) -> Time {
        self.into_iter()
            .map(|item| item.task().rest_of_serving_time)
            .sum()
    }

    pub fn push_back_option(&mut self, value: Option<T>) {
        if let Some(value) = value {
            self.tasks.push_back(value);
        }
    }

    pub fn iter(&self) -> std::collections::vec_deque::Iter<'_, T> {
        self.tasks.iter()
    }

    pub fn iter_mut(&mut self) -> std::collections::vec_deque::IterMut<'_, T> {
        self.tasks.iter_mut()
    }

    pub fn pop_front(&mut self) -> Option<T> {
        self.tasks.pop_front()
    }

    pub fn push_back(&mut self, item: T) {
        self.tasks.push_back(item);
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    pub fn front_mut(&mut self) -> Option<&mut T> {
        self.tasks.front_mut()
    }

    pub fn back_mut(&mut self) -> Option<&mut T> {
        self.tasks.back_mut()
    }

    pub fn task_with_id(&self, id: usize) -> Option<&T> {
        self.tasks.iter().find(|x| x.task().id == id)
    }

    pub fn count_tasks(&self) -> usize {
        self.tasks.len()
    }
}
