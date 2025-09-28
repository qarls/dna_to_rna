use clap::Parser;
const ABOUT_MESSAGE: &str = "Conversion of DNA to RNA in the fashion of coding to mRNA.";

#[derive(Parser)]
#[command(version, about = ABOUT_MESSAGE, long_about = None)]
struct Cli {
    /// Use a string
    strand: String,
}

//going to program this so it's easily invertible
fn convert(input: &String, is_dna: bool) -> String {
    let (input_pyramidine, output_pyramidine /*, mut output*/) = match is_dna {
        true => ('T', 'U'),
        false => ('U', 'T'),
    };

    let mut output = String::new();

    for char in input.chars() {
        match char {
            'A' => output.push_str("A"),
            'C' => output.push_str("C"),
            'G' => output.push_str("G"),
            input_pyramidine => output.push_str(&output_pyramidine.to_string()),
        }
    }

    output
}

fn main() {
    type Strand = String;
    let args = Cli::parse();
    let strand = args.strand;

    //placeholder incase i make this invertible
    let is_dna = true;

    //convert and print
    println!("{}", convert(&strand, is_dna));
}
