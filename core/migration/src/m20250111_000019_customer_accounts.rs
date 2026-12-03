use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Incrementado na troca de senha para invalidar JWTs já emitidos.
        manager
            .alter_table(
                Table::alter()
                    .table(Users::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(Users::TokenVersion)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .to_owned(),
            )
            .await?;

        let mut table = Table::create();
        table
            .table(CustomerAddresses::Table)
            .if_not_exists()
            .col(ColumnDef::new(CustomerAddresses::Id).uuid().not_null().primary_key())
            .col(ColumnDef::new(CustomerAddresses::CustomerId).uuid().not_null())
            .col(ColumnDef::new(CustomerAddresses::Label).string_len(60))
            .col(ColumnDef::new(CustomerAddresses::RecipientName).string_len(150).not_null())
            .col(ColumnDef::new(CustomerAddresses::Phone).string_len(32))
            .col(ColumnDef::new(CustomerAddresses::Zip).string_len(20).not_null())
            .col(ColumnDef::new(CustomerAddresses::Street).string_len(200).not_null())
            .col(ColumnDef::new(CustomerAddresses::Number).string_len(30))
            .col(ColumnDef::new(CustomerAddresses::Complement).string_len(120))
            .col(ColumnDef::new(CustomerAddresses::Neighborhood).string_len(120))
            .col(ColumnDef::new(CustomerAddresses::City).string_len(120).not_null())
            .col(ColumnDef::new(CustomerAddresses::State).string_len(60).not_null())
            .col(
                ColumnDef::new(CustomerAddresses::IsDefault)
                    .boolean()
                    .not_null()
                    .default(false),
            );
        for column in [CustomerAddresses::CreatedAt, CustomerAddresses::UpdatedAt] {
            table.col(
                ColumnDef::new(column)
                    .timestamp_with_time_zone()
                    .not_null()
                    .default(Expr::current_timestamp()),
            );
        }
        table.foreign_key(
            ForeignKey::create()
                .name("fk_customer_addresses_customer")
                .from(CustomerAddresses::Table, CustomerAddresses::CustomerId)
                .to(Users::Table, Users::Id)
                .on_delete(ForeignKeyAction::Cascade),
        );
        manager.create_table(table.to_owned()).await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_customer_addresses_customer")
                    .table(CustomerAddresses::Table)
                    .col(CustomerAddresses::CustomerId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(CustomerAddresses::Table).to_owned())
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(Users::Table)
                    .drop_column(Users::TokenVersion)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
    TokenVersion,
}

#[derive(DeriveIden)]
enum CustomerAddresses {
    Table,
    Id,
    CustomerId,
    Label,
    RecipientName,
    Phone,
    Zip,
    Street,
    Number,
    Complement,
    Neighborhood,
    City,
    State,
    IsDefault,
    CreatedAt,
    UpdatedAt,
}
