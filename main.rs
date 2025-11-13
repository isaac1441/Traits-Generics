struct Undergrad {
    name: String,
    major: String,
    gpa: f32,
}

struct Grad {
    name: String,
    major: String,
    gpa: f32,
    thesis: String,
}

trait ShowInfo {
    fn show_info(&self);
}

impl ShowInfo for Undergrad {
    fn show_info(&self) {
        println!("Undergrad {}, Major {}, GPA {:.2}", self.name, self.major, self.gpa);
    }
}

impl ShowInfo for Grad {
    fn show_info(&self) {
        println!("Grad {}, Major {}, GPA {:.2}, Thesis - {}", self.name, self.major, self.gpa, self.thesis);
    }
}

struct Enrollment<T: ShowInfo> {
    students: Vec<T>,
}

impl<T: ShowInfo> Enrollment<T> {
    fn new() -> Self {
        Enrollment { students: Vec::new() }
    }

    fn addStudent(&mut self, student: T) {
        self.students.push(student);
    }

    fn displayStudents(&self) {
        for s in &self.students {
            s.show_info();
        }
    }
}

fn main() {
    let u1 = Undergrad {
        name: "Bingus".into(),
        major: "Computer Science".into(),
        gpa: 3.8,
        
    };

    let g1 = Grad {
        name: "Earl".into(),
        major: "Physics".into(),
        gpa: 3.9,
        thesis: "Quantum Entanglement".into(),
    };

    let mut undergrads = Enrollment::new();
    undergrads.addStudent(u1);

    let mut grads = Enrollment::new();
    grads.addStudent(g1);

    undergrads.displayStudents();
    grads.displayStudents();
}
