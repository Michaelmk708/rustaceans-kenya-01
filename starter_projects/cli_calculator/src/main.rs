pub fn add(x:i32,y:i32)->i32{
     x+y
}

pub fn subtract(X:i32,y:i32)->i32{
    X-y
}

pub fn divide(x:i32,y:i32)-> i32{
     x/y
}
pub fn multiply(x:i32,y:i32)->i32{
    x*y
}
fn main(){
    let  num1=20;
    let  num2=40;
    let result=subtract(num1,num2);
    println!("{result}");
}