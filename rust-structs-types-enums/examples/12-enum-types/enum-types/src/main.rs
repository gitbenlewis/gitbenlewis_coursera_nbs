#[derive(Debug)]
enum WineRegions {
    Bordeaux,
    Burgundy,
    Champagne,
    Tuscany,
    Rioja,
    NapaValley,
    Piedmont,
    Sonoma,
}

struct Wine {
    name: String,
    region: WineRegions, // wine regions used as a type
}

fn supported_regions(w: &WineRegions) {
    match w {
        WineRegions::Rioja => println!("Rioja is supported!"),
        WineRegions::Piedmont => println!("Piedmont is supported!"),
        WineRegions::Sonoma => println!("Sonoma is supported!"),
        _ => println!("{:?} is not supported!", w),
    }
}

fn region_popularity(region: &WineRegions) -> &'static str {
    match region {
        WineRegions::Bordeaux => "Highly Popular",
        WineRegions::Burgundy => "Highly Popular",
        WineRegions::Champagne => "Highly Popular",
        WineRegions::Tuscany => "Very Popular",
        WineRegions::Rioja => "Popular",
        WineRegions::NapaValley => "Very Popular",
        WineRegions::Piedmont => "Popular",
        WineRegions::Sonoma => "Popular",
    }
}

fn main() {
    let wine1 = Wine {
        name: String::from("Chateau Margaux"),
        region: WineRegions::Bordeaux,
    };

    let wine2 = Wine {
        name: String::from("Barolo"),
        region: WineRegions::Piedmont,
    };

    let wine3 = Wine {
        name: String::from("Sonoma Pinot Noir"),
        region: WineRegions::Sonoma,
    };


    println!("Wine 1: {} from {:?}", wine1.name, wine1.region);
    println!("Wine 2: {} from {:?}", wine2.name, wine2.region);
    println!("Wine 3: {} from {:?}", wine3.name, wine3.region);
    supported_regions(&wine1.region);
    supported_regions(&wine2.region);
    supported_regions(&wine3.region);
    supported_regions(&WineRegions::Rioja);
    supported_regions(&WineRegions::Piedmont);
    supported_regions(&WineRegions::Sonoma);


    println!("Wine 1: {}", region_popularity(&wine1.region));
    println!("Wine 2: {}", region_popularity(&wine2.region));
    println!("Wine 3: {}", region_popularity(&wine3.region));

    for region in [
        WineRegions::Burgundy,
        WineRegions::Champagne,
        WineRegions::Tuscany,
        WineRegions::NapaValley,
    ] {
        println!("{:?}: {}", region, region_popularity(&region));
    }
}
