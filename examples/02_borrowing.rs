fn main(){
    let mut michael=String::from("chapter 1");

    let reader_1=&michael;
    let reader_2=&michael;
    println!("{reader_1} and {reader_2}");
    let writer=&mut michael;
    writer.push_str("dedication");
    println!("{writer}");
}
