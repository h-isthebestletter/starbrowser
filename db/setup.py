import sqlite3, requests, os, csv
from io import StringIO

SQL_DATABASE_NAME = os.path.join("db", "hygstars.db")

def int_or_none(i):
    if i is None or i == "":
        return None
    return int(i)

def float_or_none(i):
    if i is None or i == "":
        return None
    return float(i)

def str_or_none(s):
    if s == "": return None
    return s

def parse_csv(csv_str):
    ret = []
    reader = csv.reader(StringIO(csv_str), delimiter=",", quotechar='"')
    next(reader)
    for row in reader:
        # print(split_row)
        ret.append([
        	int_or_none(row[0]),   # "id"	             INTEGER PRIMARY KEY NOT NULL,
        	int_or_none(row[1]),                # "hip"	         TEXT,
        	int_or_none(row[2]),                # "hd"	             TEXT,
        	row[3],                # "hr"	             TEXT,
        	row[4],                # "gl"	             TEXT,
        	row[5],                # "bf"	             TEXT,
        	row[6],                # "proper"	         TEXT,
        	float_or_none(row[7]), # "ra"	             REAL,
        	float_or_none(row[8]), # "dec"	         REAL,
        	float_or_none(row[9]), # "dist"	         REAL,
        	float_or_none(row[10]),# "pmra"	         REAL,
        	float_or_none(row[11]),# "pmdec"	         REAL,
        	float_or_none(row[12]),# "rv"	             REAL,
        	float_or_none(row[13]),# "mag"	         REAL,
        	float_or_none(row[14]),# "absmag"	         REAL,
        	row[15],               # "spect"	         TEXT,
        	float_or_none(row[16]),# "ci"	             REAL,
        	float_or_none(row[17]),# "x"	             REAL,
        	float_or_none(row[18]),# "y"	             REAL,
        	float_or_none(row[19]),# "z"	             REAL,
        	float_or_none(row[20]),# "vx"	             REAL,
        	float_or_none(row[21]),# "vy"	             REAL,
        	float_or_none(row[22]),# "vz"	             REAL,
        	float_or_none(row[23]),# "rarad"	         REAL,
        	float_or_none(row[24]),# "decrad"	         REAL,
        	float_or_none(row[25]),# "pmrarad"	     REAL,
        	float_or_none(row[26]),# "pmdecrad"	     REAL,
        	row[27],               # "bayer"	         TEXT,
        	int_or_none(row[28]),               # "flam"	         TEXT,
        	row[29],               # "con"	         TEXT,
        	int_or_none(row[30]),  # "comp"	         INTEGER,
        	int_or_none(row[31]),  # "comp_primary"    INTEGER,
        	row[32],               # "base"	         TEXT,
        	float_or_none(row[33]),# "lum"	         REAL,
        	row[34],               # "var"	         TEXT,
        	row[35],               # "var_min"	     TEXT,
        	row[36],               # "var_max"	     TEXT
        ])

    return ret

def parse_csv_lean(csv_str):
    ret = []
    reader = csv.reader(StringIO(csv_str), delimiter=",", quotechar='"')
    next(reader)
    for row in reader:
        ret.append([
        	int_or_none(row[0]),   # "id"	             INTEGER PRIMARY KEY NOT NULL,
        	int_or_none(row[1]),                # "hip"	         TEXT,
        	int_or_none(row[2]),                # "hd"	             TEXT,
        	str_or_none(row[6]),                # "proper"	         TEXT,
        	float_or_none(row[14]),# "absmag"	         REAL,
        	float_or_none(row[16]),# "ci"	             REAL,
        	float_or_none(row[17]),# "x"	             REAL,
        	float_or_none(row[18]),# "y"	             REAL,
        	float_or_none(row[19]),# "z"	             REAL,
        	str_or_none(row[27]),               # "bayer"           TEXT,
        	int_or_none(row[28]),               # "flam"	         TEXT,
        	str_or_none(row[29]),               # "con"             TEXT,
        ])
    return ret

def parse_lines(lines):
    ret = []
    i = 1
    for line in lines.split("\n"):
        for hip in line.split(" ")[2:]:
            if hip.strip() != "":
                ret.append([i, int_or_none(hip)])
                i += 1

    return ret
    
def main():
    if os.path.exists(SQL_DATABASE_NAME):
        yesno = input(f"Script detected an already-existing database `{SQL_DATABASE_NAME}`, \
do you want to delete it? Script cannot continue if not deleted. (y/n) ")
        if yesno != "y":
            print("Aborted.")
            return
        else:
            os.remove(SQL_DATABASE_NAME)

    conn = sqlite3.connect(SQL_DATABASE_NAME)
    cur = conn.cursor()

    hyg = requests.get("https://raw.githubusercontent.com/astronexus/HYG-Database/main/hyg/CURRENT/hygdata_v41.csv").text

    lean = input("Do you want to create a leaner version of the database, which excludes all data that is not used? (y/n) ")
    if lean == "y":
        stmt1 = """
            CREATE TABLE "stars" (
                "id" INTEGER PRIMARY KEY NOT NULL,
                "hip" INTEGER,
                "hd" INTEGER,
                "proper" TEXT,
                "absmag" REAL,
                "ci" REAL,
                "x" REAL,
                "y" REAL,
                "z" REAL,
                "bayer" TEXT,
                "flam" INTEGER,
                "con" TEXT
            )
        """

        cur.execute(stmt1)
        for row in parse_csv_lean(hyg):
            cur.execute("INSERT INTO stars VALUES(?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)", row)
        conn.commit()
    else:
        stmt1 = """
            CREATE TABLE "stars" (
            	"id"	        INTEGER PRIMARY KEY NOT NULL,
            	"hip"	        INTEGER,
            	"hd"	        INTEGER,
            	"hr"	        INTEGER,
            	"gl"	        TEXT,
            	"bf"	        TEXT,
            	"proper"	    TEXT,
            	"ra"	        REAL,
            	"dec"	        REAL,
            	"dist"	        REAL,
            	"pmra"	        REAL,
            	"pmdec"	        REAL,
            	"rv"	        REAL,
            	"mag"	        REAL,
            	"absmag"	    REAL,
            	"spect"	        TEXT,
            	"ci"	        REAL,
            	"x"	            REAL,
            	"y"	            REAL,
            	"z"	            REAL,
            	"vx"	        REAL,
            	"vy"	        REAL,
            	"vz"	        REAL,
            	"rarad"	        REAL,
            	"decrad"	    REAL,
            	"pmrarad"	    REAL,
            	"pmdecrad"	    REAL,
            	"bayer"	        TEXT,
            	"flam"	        TEXT,
            	"con"	        TEXT,
            	"comp"	        INTEGER,
            	"comp_primary"	INTEGER,
            	"base"	        TEXT,
            	"lum"	        REAL,
            	"var"	        TEXT,
            	"var_min"	    TEXT,
            	"var_max"	    TEXT
            )
        """

        cur.execute(stmt1)
        for row in parse_csv(hyg):
            cur.execute("INSERT INTO stars VALUES(?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)", row)
        conn.commit()

    stmt2 = """
        CREATE TABLE "lines" (
        	"id"	INTEGER PRIMARY KEY NOT NULL,
        	"hip"	TEXT NOT NULL
        )
    """
    cur.execute(stmt2)
    lines = requests.get("https://raw.githubusercontent.com/Stellarium/stellarium/master/skycultures/modern/constellationship.fab").text
    for row in parse_lines(lines):
        cur.execute("INSERT INTO lines VALUES(?, ?)", row)
    conn.commit()
    conn.close()


if __name__ == "__main__":
    main()
