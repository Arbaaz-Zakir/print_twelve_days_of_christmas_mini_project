fn main() {
    let lyrics = ["a partridge in a pear tree.", "Two turtle doves,", "Three French hens,", "Four calling birds,", "Five gold rings,", "Six geese a-laying,", 
        "Seven swans a-swimming,", "Eight maids a-milking,", "Nine ladies dancing,", "Ten lords a-leaping,", 
        "Eleven pipers piping,", "Twelve drummers drumming,"];

    let days = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];

    'song_loop: for (mut index, day) in days.iter().enumerate() {

        println!("--------------------------------------------------\n");
        println!("On the {day} day of Christmas,\nmy true love sent to me");
        if index == 0 {
            println!("{}", lyrics[index]);
            continue 'song_loop;
        }
        while index > 0 {
            println!("{}", lyrics[index]);
            index-=1;
        }

        println!("And {}", {lyrics[0]});

    }

}
