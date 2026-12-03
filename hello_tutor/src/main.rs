#[derive(Debug)]
struct Rectangle {
    length: u32,
    width: u32,
}

impl Rectangle {
    fn new(length: u32, width: u32) -> Rectangle {
        Rectangle { length, width }
    }
    #[allow(dead_code)]
    fn area(&self) -> u32 {
        self.length * self.width
    }
    #[allow(dead_code)]
    fn perimeter(&self) -> u32 {
        2 * (self.length + self.width)
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        match self.length > other.length && self.width > other.width {
            true => true,
            false => false,
        }
    }
}

fn main() {
    let big = Rectangle::new(30, 50);
    let small = Rectangle::new(10, 40);
    let bigger = Rectangle::new(35, 55);

    match big.can_hold(&small) {
        true => println!("The {:?} can hold {:?}", big, small),
        false => println!("The {:?} can't hold {:?}", big, small),
    }
    match small.can_hold(&big) {
        true => println!("The {:?} can hold {:?}", small, big),
        false => println!("The {:?} can't hold {:?}", small, big),
    }
    match big.can_hold(&bigger) {
        true => println!("The {:?} can hold {:?}", big, bigger),
        false => println!("The {:?} can't hold {:?}", big, bigger),
    }
}

/*struct Account {
    id: u32,
    balance: u64,
}

impl Account {
    fn new(id: u32, balance: u64) -> Account {
        Account { id, balance }
    }

    fn deposit(&mut self, amount: u64) -> Option<u64> {
        match self.balance.checked_add(amount) {
            Some(new_balance) => {
                self.balance = new_balance;
                Some(new_balance)
            }
            None => None,
        }
    }

    fn withdraw(&mut self, amount: u64) -> Option<u64> {
        match self.balance.checked_sub(amount) {
            Some(rem_balance) => {
                self.balance = rem_balance;
                Some(rem_balance)
            }
            None => None,
        }
    }
}

fn main() {
    let mut acc1 = Account::new(21, 100);
    println!("======= Transactions for Account {:?} =======", acc1.id);
    match acc1.deposit(50) {
        Some(rem_balance) => println!("Deposit Success!, Your Remaining Balance is {rem_balance}"),
        None => println!("Failed to Deposit, Balance {:?}", acc1.balance),
    }
    match acc1.withdraw(500) {
        Some(rem_balance) => {
            println!("Withdrawl Success!, Your Remaining Balance is {rem_balance}")
        }
        None => println!("Failed to Withdraw, Balance {:?}", acc1.balance),
    }
    match acc1.withdraw(30) {
        Some(rem_balance) => {
            println!("Withdrawl Success!, Your Remaining balance is {rem_balance}")
        }
        None => println!("Failed to Withdraw, Balance {:?}", acc1.balance),
    }
    match acc1.deposit(u64::MAX) {
        Some(rem_balance) => println!("Deposit Success!, Your Remaining Balance is {rem_balance}"),
        None => println!("Failed to Deposit, Balance {:?}", acc1.balance),
    }
}*/
