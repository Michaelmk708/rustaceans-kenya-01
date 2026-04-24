fn main(){
    let michael=String::from("Secret Notebook");
    let mut student=michael.clone();
    let writer=&mut student;
    writer.push_str("chapter 1");
    println!("{michael} and {student}");

}