CREATE TABLE services (
    id TEXT PRIMARY KEY, name TEXT NOT NULL, minutes INTEGER NOT NULL CHECK(minutes IN (30,60,90)), price_cents INTEGER NOT NULL
);
CREATE TABLE professionals (id TEXT PRIMARY KEY, name TEXT NOT NULL);
INSERT INTO services VALUES ('cut','Corte de cabello',30,2500), ('style','Corte + estilo',60,4500), ('color','Sesión de color',90,7500);
INSERT INTO professionals VALUES ('alex','Alex Rivera'), ('sam','Sam Torres');
CREATE TABLE bookings (
    id TEXT PRIMARY KEY,
    customer TEXT NOT NULL CHECK(length(trim(customer)) BETWEEN 2 AND 60),
    service_id TEXT NOT NULL REFERENCES services(id),
    professional_id TEXT NOT NULL REFERENCES professionals(id),
    start_at INTEGER NOT NULL,
    end_at INTEGER NOT NULL CHECK(end_at > start_at)
);
CREATE INDEX bookings_availability ON bookings(professional_id,start_at,end_at);
-- SQLite serializes writers. The check runs inside the same INSERT statement,
-- so concurrent clients cannot both pass an application-level preflight check.
CREATE TRIGGER prevent_booking_overlap BEFORE INSERT ON bookings
BEGIN
    SELECT RAISE(ABORT, 'booking_overlap') WHERE EXISTS (
        SELECT 1 FROM bookings
        WHERE professional_id = NEW.professional_id
          AND start_at < NEW.end_at AND end_at > NEW.start_at
    );
END;
CREATE TRIGGER prevent_booking_overlap_update BEFORE UPDATE ON bookings
BEGIN
    SELECT RAISE(ABORT, 'booking_overlap') WHERE EXISTS (
        SELECT 1 FROM bookings
        WHERE professional_id = NEW.professional_id AND id <> NEW.id
          AND start_at < NEW.end_at AND end_at > NEW.start_at
    );
END;
