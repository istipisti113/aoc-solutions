use std::cmp::Ordering;

pub fn p1() {
    assert_eq!(6, get_steps('y', 'y'));
    assert_eq!(5, get_steps('r', 'v'));
    assert_eq!(5, get_steps('v', 'b'));
    assert_eq!(3, get_steps('b', 'o'));

    println!("2026 d2 p1: {}", count_steps(INPUT.chars()));
}

pub fn p2() {
    let mut instructions: Vec<char> = INPUT.chars().collect();

    // I realised that this variable is not necessary, 
    // checking agains 'r' all the time produces the same list
    let mut current = 'r'; 

    let mut ordered: Vec<char> = vec![];

    for _ in 0..instructions.len() {
        let new = (0..instructions.len()).max_by(|a, b| {
            get_steps(current, instructions[*a]).cmp(&get_steps(current, instructions[*b]))
        }).unwrap();
        ordered.push(instructions[new]);
        current = instructions[new];
        instructions.remove(new);
    }

    println!("2026 d2 p2: {}", count_steps(ordered));
}

pub fn count_steps<T>(instructions: T) -> u32 where T: IntoIterator<Item = char> {
    let mut current_pos = 'r';
    let mut steps = 0;
    for target in instructions {
        steps += get_steps(current_pos, target);
        current_pos = target;
    }
    steps
}

fn get_pos(instruction: char) -> u32 {
    COLORS.iter().position(|x| x==&instruction).unwrap() as u32
}

fn get_steps(start: char, end: char) -> u32 {
    let origin: u32 = get_pos(start);
    let target: u32 = get_pos(end);

    if origin == target {
        return 6;
    } else if origin < target {
        return target-origin;
    } else {
        return 6-(origin-target);
    }
}

static COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

static INPUT: &'static str = "yyyrggroovgrgoryryvrvoogryyyvygrvrrgyrvyrgroggroggyvgryvvgyvogrgorgoroogggryrovryyooroyrvrvoyyoyvygvrryoyvorygggrryorogoyvogrrggyvoyovvrgogyyogrgrrrrogvrrrrrgyyoryrrygvggrrrroyrgrygororvggoygrvrgrryyryvyggrgrrrgrgorrvrggorryroogyyygyoyryvrgrgrrryrryryyogogovogoggrrryvrovroyyyrrvrrryyrrrvgggroogyyyrogvgyrogrggoygrovyvrygyrvoyroogvgorvvrorggvrvvvgrggggroyvogygvgoggvrogogyooyorrgyygyoooggrgryoygrgvrrrrryrryroogryovyovryrorooyrorygyvorgovyryvrgryrygryrrygoygorororrryvoovrryoryggrgrvyyrrrgvrrororgvgrgrroryoyygryrorrgooogyyoogoroygygyyyrgoyyogrrrvoyorrogogrggoygrrrvgoyvoyrggryrovvgoorgryorvgrgvroogorggrrovyrryyvrrryvrgggggorryyrggrgrorogrggogygvyrrrggoyryogoyygovrrvgyrvvrrrgryggyyrgrrrggrrgrvrvyrvyrrvrgygrrygrooyvyoovvyyrorrggogrgrorrvyrrroyoggyorrygoogorvgorrvgyvoggroyogrrovgrgoogrrovvogovvyryvyggyoygoyyvvvyvryvoyyyryyrrgrgryvoorrvyrvrggryogygrroygogyvrrrrooyoyrroryyoroorgvgogrrygyorovvoygoggrgoyygyyoorvryyvrgrggvorrgryoooyoygryyovrgoryyyvryrygyyroygoyovvrrgrygyygogrroo";
//static INPUT: &'static str = "vbgyor";
