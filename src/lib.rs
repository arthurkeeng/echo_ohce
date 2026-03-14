use std::{env, error::Error, fs::File, io::Read, process};

pub struct Config{
    pub query : String , 
    pub filename : String, 
    pub case_insensitive : bool
}

impl Config{
    pub fn new(args : &[String])->Result<Self , &'static str>{
        if args.len() < 3 {
            return Err("Insufficient arguments");
        }
        if args.len() == 3 {

            return Ok(Self{
                query : args[1].clone(),
                filename : args[2].clone(),
                case_insensitive : false
            });
        }
        else{
            return Ok(Self{
                query : args[1].clone(),
                filename : args[2].clone(),
                case_insensitive : true
            });

        }
    }
}

pub fn search <'a>(query : &str , contents : &'a str) -> Vec<&'a str>{
    let mut lines = vec![];
    for line in contents.lines(){
        if line.contains(query){
            lines.push(line);
        }
    }
    lines
}

pub fn search_case_insensitive<'a>(query : &str , contents : &'a str) ->Vec<&'a str>{
    println!("caes insensitive ran");
    let mut lines = vec![];
    for line in contents.lines(){
        if line.to_lowercase().contains(&query.to_lowercase()){
            lines.push(line);
        }

        
    }
    lines
}


pub fn run (config : Config) -> Result<()  , Box<dyn Error>> {
    let Config{query , filename, case_insensitive} = config;
    let mut  contents = String::new();
    let mut file =  File::open(filename)?.read_to_string(&mut contents)?;
    let func = match case_insensitive{
        true => search_case_insensitive,
        false => search
    };
    for line in func(&query , &contents){
        println!("{}" , line);
    }
    Ok(())
}