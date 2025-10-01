#[derive(Debug)]
pub enum OrderType {
    Buy,
    Sell,
}

#[derive(Debug)]
pub struct Order {
    pub order_type: OrderType,
    pub volume: u64,
    pub price: u64,
    pub time: i64,
}

#[derive(Debug)]
pub struct Price {
    pub amount: u64,
    pub orders: Vec<Order>,
}

#[derive(Debug)]
pub struct OrderBook {
    pub bids: Vec<Price>,
    pub asks: Vec<Price>,
}

impl OrderBook {
    fn add_new_price(prices: &mut Vec<Price>, price: Price, desc: bool) {
        let mut left = 0;
        let mut right = prices.len();

        if desc {
            while left < right {
                let mid = (left + right) / 2;

                if prices[mid].amount < price.amount {
                    right = mid;
                } else {
                    left = mid + 1;
                }
            }
        } else {
            while left < right {
                let mid = (left + right) / 2;

                if prices[mid].amount > price.amount {
                    right = mid;
                } else {
                    left = mid + 1;
                }
            }
        }

        prices.insert(left, price);
    }

    pub fn new() -> Self {
        Self { bids: Vec::new(), asks: Vec::new() }
    }

    pub fn place_order(&mut self, order: Order) {
        match order.order_type {
            OrderType::Buy => {
                if order.volume == 0 {
                    return;
                }

                if let Some(price) = self.bids.iter_mut().find(|p| p.amount == order.price) {
                    price.orders.push(order);
                } else {
                    let mut new_price = Price { amount: order.price, orders: Vec::new() };
                    new_price.orders.push(order);
                    OrderBook::add_new_price(&mut self.bids, new_price, true);
                }
            }

            OrderType::Sell => {
                if order.volume == 0 {
                    return;
                }
                if let Some(price) = self.asks.iter_mut().find(|p| p.amount == order.price) {
                    price.orders.push(order);
                } else {
                    let mut new_price = Price { amount: order.price, orders: Vec::new() };
                    new_price.orders.push(order);
                    OrderBook::add_new_price(&mut self.asks, new_price, false);
                }
            }
        }

        // Match order immediately after placement
        self.match_orders()
    }

    fn match_orders(&mut self) {
        while
            let (Some(best_buy_price), Some(best_sell_price)) = (
                self.bids.first_mut(),
                self.asks.first_mut(),
            )
        {
            if best_buy_price.amount < best_sell_price.amount {
                return;
            }

            println!("\nTrading Buy {:?} and Sell {:?}\n", best_buy_price, best_sell_price);

            if best_buy_price.orders[0].volume == best_sell_price.orders[0].volume {
                best_buy_price.orders.remove(0);
                best_sell_price.orders.remove(0);
            } else if best_buy_price.orders[0].volume > best_sell_price.orders[0].volume {
                best_buy_price.orders[0].volume -= best_sell_price.orders[0].volume;
                best_sell_price.orders.remove(0);
            } else {
                best_sell_price.orders[0].volume -= best_buy_price.orders[0].volume;
                best_buy_price.orders.remove(0);
            }

            // Clean up empty price orders
            if best_buy_price.orders.is_empty() {
                self.bids.remove(0);
            }

            if best_sell_price.orders.is_empty() {
                self.asks.remove(0);
            }
        }
    }
}

fn main() {
    let buy_order_1 = Order { volume: 10, price: 100, order_type: OrderType::Buy, time: 100001 };
    let buy_order_2 = Order { volume: 10, price: 200, order_type: OrderType::Buy, time: 100002 };
    let buy_order_3 = Order { volume: 10, price: 300, order_type: OrderType::Buy, time: 100003 };
    let buy_order_4 = Order { volume: 10, price: 400, order_type: OrderType::Buy, time: 100004 };
    let buy_order_5 = Order { volume: 10, price: 500, order_type: OrderType::Buy, time: 100005 };

    let sell_order_1 = Order { volume: 11, price: 550, order_type: OrderType::Sell, time: 200001 };
    let sell_order_2 = Order { volume: 11, price: 450, order_type: OrderType::Sell, time: 200002 };
    let sell_order_3 = Order { volume: 11, price: 350, order_type: OrderType::Sell, time: 200003 };
    let sell_order_4 = Order { volume: 11, price: 250, order_type: OrderType::Sell, time: 200004 };
    let sell_order_5 = Order { volume: 11, price: 150, order_type: OrderType::Sell, time: 200005 };

    let mut order_book = OrderBook::new();

    order_book.place_order(buy_order_1);
    order_book.place_order(buy_order_2);
    order_book.place_order(buy_order_3);
    order_book.place_order(buy_order_4);
    order_book.place_order(buy_order_5);

    order_book.place_order(sell_order_1);
    order_book.place_order(sell_order_2);
    order_book.place_order(sell_order_3);
    order_book.place_order(sell_order_4);
    order_book.place_order(sell_order_5);

    println!("{:?}", order_book);
}
