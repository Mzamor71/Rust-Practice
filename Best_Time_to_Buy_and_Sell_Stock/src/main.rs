pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut min_price = i32::MAX;
        let mut max_profit = 0;

        for price in prices{
            if price < min_price{
                min_price = price;
        }
        else{
            let profit = price - min_price;
            if profit > max_profit{
                max_profit = profit;
            }
        }
    }
    max_profit
}

fn main(){
    let  prices = vec![4,5,8,2,3,4];
    println!("Max_Profit: {:?}", max_profit(prices));
}