#[derive(Debug)]
pub enum OrderType {
    Buy,
    Sell,
}

#[derive(Debug)]
pub struct Order {
    order_type: OrderType,
    volume: u64,
    price: u64,
}

#[derive(Debug)]
pub struct OrderBook {
    bids: Vec<Order>,
    asks: Vec<Order>,
}

impl OrderBook {
    fn binary_insert(orders: &mut Vec<Order>, order: Order, desc: bool) {
        let mut left = 0;
        let mut right = orders.len();

        if desc {
            while left < right {
                let mid = (left + right) / 2;

                if orders[mid].price < order.price {
                    right = mid;
                } else {
                    left = mid + 1;
                }
            }
        } else {
            while left < right {
                let mid = (left + right) / 2;

                if orders[mid].price > order.price {
                    right = mid;
                } else {
                    left = mid + 1;
                }
            }
        }

        orders.insert(left, order);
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
                // self.bids.push(order);
                // self.bids.sort_by_key(|o| o.price);
                // self.bids.reverse();
                OrderBook::binary_insert(&mut self.bids, order, true);
            }

            OrderType::Sell => {
                if order.volume == 0 {
                    return;
                }
                OrderBook::binary_insert(&mut self.asks, order, false)
                // self.asks.push(order);
                // self.asks.sort_by_key(|o| o.price);
            }
        }
    }

    pub fn match_orders(&mut self) {
        while
            let (Some(best_buy_order), Some(best_sell_order)) = (
                self.bids.first_mut(),
                self.asks.first_mut(),
            )
        {
            if best_buy_order.price < best_sell_order.price {
                return;
            }

            println!("Trading Buy {:?} and Sell {:?}", best_buy_order, best_sell_order);

            if best_buy_order.volume == best_sell_order.volume {
                self.bids.remove(0);
                self.asks.remove(0);
            } else if best_buy_order.volume > best_sell_order.volume {
                best_buy_order.volume -= best_sell_order.volume;
                self.asks.remove(0);
            } else {
                best_sell_order.volume -= best_buy_order.volume;
                self.bids.remove(0);
            }
        }
    }
}

fn main() {
    let buy_order_1 = Order { volume: 10, price: 100, order_type: OrderType::Buy };
    let buy_order_2 = Order { volume: 10, price: 200, order_type: OrderType::Buy };
    let buy_order_3 = Order { volume: 10, price: 300, order_type: OrderType::Buy };
    let buy_order_4 = Order { volume: 10, price: 400, order_type: OrderType::Buy };
    let buy_order_5 = Order { volume: 10, price: 500, order_type: OrderType::Buy };

    let sell_order_1 = Order { volume: 11, price: 550, order_type: OrderType::Sell };
    let sell_order_2 = Order { volume: 11, price: 450, order_type: OrderType::Sell };
    let sell_order_3 = Order { volume: 11, price: 350, order_type: OrderType::Sell };
    let sell_order_4 = Order { volume: 11, price: 250, order_type: OrderType::Sell };
    let sell_order_5 = Order { volume: 11, price: 150, order_type: OrderType::Sell };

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

    order_book.match_orders();

    println!("{:?}", order_book);
}
