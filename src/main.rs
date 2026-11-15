fn main() {
  println!("Hello, world!");

  // let 声明不可变变量
  let x = 10;
  println!("{}", x);
  // x = 11;

  let mut y = 20;
  println!("{}", y);
  y = y + 1;
  println!("{}", y); 

  // tuple
  let person = ("Alice", 22, 1.68, true);
  println!("{}", person.0);

  // array
  let numbers = [1, 2, 3, 4, 5];
  println!("{}", numbers.len())
}

/*
fn 关键字 声明函数
main 主函数 是程序的入口
()
()
println! 宏
; 语句结束符
*/